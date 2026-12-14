use std::{
    io::{self, Write},
    num::NonZeroUsize,
    ops::Range,
    sync::mpsc,
    thread,
};

use symbolica::license::{InheritedLibraryUnlock, LicenseManager};
use thiserror::Error;

use crate::{
    evaluation::{EvaluationError, Evaluator, validate_single_parameter},
    rendering::render_phase_region,
    sampling::Grid,
};

#[derive(Debug, Error)]
pub enum StreamError {
    #[error(transparent)]
    Evaluation(#[from] EvaluationError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("A rendering worker stopped before completing its strip")]
    WorkerStopped,
}

/// Write packed RGB8 strips in image order and return the number of rendering
/// threads used. The caller owns the writer and is responsible for finishing it.
///
/// `threads` is an optional upper bound. Available CPUs, the number of strips
/// and Symbolica's runtime permissions can each reduce the worker count.
pub fn stream_phase_rgb(
    evaluator: &mut Evaluator,
    grid: &Grid,
    threads: Option<NonZeroUsize>,
    output: &mut impl Write,
) -> Result<usize, StreamError> {
    validate_single_parameter(evaluator)?;
    let strips = Strips::new(grid)?;
    let available = thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    let requested = threads.unwrap_or(available).min(available).get();
    let strip_count = strips.count();
    let workers = LicenseManager::max_threads(requested.min(strip_count));

    tracing::debug!(
        requested_threads = %threads.map_or_else(|| "auto".to_owned(), |limit| limit.to_string()),
        available_threads = available.get(),
        strips = strip_count,
        workers,
        "selected rendering workers"
    );

    if workers == 1 {
        // Parsing can already hold the restricted thread permit on this thread.
        let mut buffer = strips.buffer()?;
        for rows in strips.ranges() {
            let bytes = &mut buffer[..rows.len() * strips.stride];
            render_phase_region(evaluator, grid, rows, bytes)?;
            output.write_all(bytes)?;
        }
    } else {
        strips.parallel(workers, output, || {
            let mut local = evaluator.clone();
            move |rows, bytes| render_phase_region(&mut local, grid, rows, bytes)
        })?;
    }

    Ok(workers)
}

/// Target 128 KiB per worker, with at least one complete scanline per strip.
#[derive(Clone, Copy)]
struct Strips {
    stride: usize,
    height: usize,
    rows: usize,
}

impl Strips {
    fn new(grid: &Grid) -> Result<Self, EvaluationError> {
        let stride = grid
            .width()
            .checked_mul(3)
            .ok_or(EvaluationError::ImageTooLarge)?;

        Ok(Self {
            stride,
            height: grid.height(),
            rows: (128 * 1024 / stride).clamp(1, grid.height()),
        })
    }

    fn count(self) -> usize {
        self.height.div_ceil(self.rows)
    }

    fn ranges(self) -> impl Iterator<Item = Range<usize>> {
        (0..self.height)
            .step_by(self.rows)
            .map(move |start| start..start.saturating_add(self.rows).min(self.height))
    }

    fn buffer(self) -> Result<Vec<u8>, EvaluationError> {
        let len = self.stride * self.rows;
        let mut buffer = Vec::new();

        buffer
            .try_reserve_exact(len)
            .map_err(|_| EvaluationError::ImageTooLarge)?;

        buffer.resize(len, 0);
        Ok(buffer)
    }

    fn parallel<F>(
        self,
        workers: usize,
        output: &mut impl Write,
        make_worker: impl Fn() -> F,
    ) -> Result<(), StreamError>
    where
        F: FnMut(Range<usize>, &mut [u8]) -> Result<(), EvaluationError> + Send,
    {
        let unlock = InheritedLibraryUnlock::capture();
        thread::scope(|scope| {
            let mut pipes = Vec::with_capacity(workers);

            for id in 0..workers {
                let (ready, results) = mpsc::sync_channel(1);
                let (recycle, returned) = mpsc::sync_channel(1);
                let mut buffer = self.buffer()?;
                let mut render = make_worker();
                let unlock = &unlock;

                thread::Builder::new().spawn_scoped(scope, move || {
                    let _guard = unlock.activate();

                    for rows in self.ranges().skip(id).step_by(workers) {
                        // Only the final strip can be shorter.
                        buffer.truncate(rows.len() * self.stride);
                        let result = render(rows, &mut buffer).map(|()| buffer);

                        if ready.send(result).is_err() {
                            break;
                        }

                        let Ok(next) = returned.recv() else { break };
                        buffer = next;
                    }
                })?;

                pipes.push((results, recycle));
            }

            // Each worker owns every nth strip. Reading in the same order keeps
            // memory bounded even if the first strip finishes last. Dropping the
            // channels on any error releases workers waiting for their buffers.
            for i in 0..self.count() {
                let (results, recycle) = &pipes[i % workers];
                let buffer = results.recv().map_err(|_| StreamError::WorkerStopped)??;

                output.write_all(&buffer)?;
                recycle
                    .send(buffer)
                    .map_err(|_| StreamError::WorkerStopped)?;
            }

            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use super::*;

    const STRIPS: Strips = Strips {
        stride: 3,
        height: 17,
        rows: 2,
    };

    #[test]
    fn parallel_workers_emit_in_order_including_the_short_final_strip() {
        // Exercise the scheduler with synthetic rows even on a single-thread licence.
        let last_worker_started = OnceLock::new();
        let mut image = Vec::new();
        STRIPS
            .parallel(3, &mut image, || {
                |rows, pixels| {
                    if rows.start == 0 {
                        last_worker_started.wait();
                    } else if rows.start == 4 {
                        last_worker_started.set(()).unwrap();
                    }
                    for (row, pixel) in rows.zip(pixels.as_chunks_mut::<3>().0) {
                        pixel.fill(row as u8);
                    }
                    Ok(())
                }
            })
            .unwrap();
        let expected: Vec<_> = (0..17u8).flat_map(|row| [row; 3]).collect();
        assert_eq!(image, expected);
    }

    #[test]
    fn worker_error_stops_the_stream_at_the_failed_strip() {
        let mut image = Vec::new();
        let result = STRIPS.parallel(3, &mut image, || {
            |rows, _| {
                if rows.start == 6 {
                    return Err(EvaluationError::ImageTooLarge);
                }
                Ok(())
            }
        });
        assert!(matches!(
            result,
            Err(StreamError::Evaluation(EvaluationError::ImageTooLarge))
        ));
        assert_eq!(image.len(), 6 * STRIPS.stride);
    }

    #[test]
    fn writer_error_releases_workers_waiting_for_buffers() {
        // A fixed-size slice accepts the first strip and one byte of the next.
        let mut bytes = [0; 7];
        let result = STRIPS.parallel(3, &mut &mut bytes[..], || |_, _| Ok(()));
        assert!(matches!(result, Err(StreamError::Io(e)) if e.kind() == io::ErrorKind::WriteZero));
    }
}

use phase_core::{
    evaluation::{EvaluationError, Evaluator, build_evaluator, evaluate_coordinates},
    expressions::parse,
    rendering::{phase_color, render_phase_region, render_phase_rgb},
    sampling::{Domain, Grid, GridDomain, PolarDomain},
};

fn compile(source: &str) -> Evaluator {
    build_evaluator(parse(source).unwrap(), &[parse("z").unwrap()], &[], &[]).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
proptest::proptest! {
    // Integration tests live outside src, so keep failing seeds beside this file.
    #![proptest_config(proptest::test_runner::Config::with_failure_persistence(
        proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions")
    ))]

    #[test]
    fn arbitrary_strip_partitions_match_a_full_render(
        width in 1usize..=25,
        strip_heights in proptest::collection::vec(1usize..=7, 1..=8),
        polar in proptest::bool::ANY,
        conditional in proptest::bool::ANY,
    ) {
        let domain = if polar {
            GridDomain::from(PolarDomain::new((0.0, 2.0), (-3.0, 3.0)).unwrap())
        } else {
            GridDomain::from(Domain::new((-1.0, 2.0), (-2.0, 1.0)).unwrap())
        };

        let height = strip_heights.iter().sum();
        let grid = Grid::new(domain.clone(), (width, height)).unwrap();

        let mut evaluator = compile(if conditional { "if(z, z^2, -1)" } else { "z^2 + 1" });
        let expected = render_phase_rgb(&mut evaluator, domain, (width, height)).unwrap();

        // Work backwards so each strip must use global image coordinates.
        let stride = width * 3;
        let mut actual = vec![0; height * stride];
        let mut end = height;

        for rows in strip_heights {
            let start = end - rows;
            let strip = &mut actual[start * stride..end * stride];
            render_phase_region(&mut evaluator, &grid, start..end, strip).unwrap();
            end = start;
        }

        proptest::prop_assert_eq!(actual, expected);
    }
}

/// Calculate complex input points in image order directly from the domain edges.
///
/// These small fixtures can use the textbook formula measured from one edge.
/// Calling the renderer's grid helpers here would repeat any sampling error
/// shared by the full image and its strips.
fn reference_pixel_centres(
    domain: &GridDomain,
    (width, height): (usize, usize),
) -> Vec<(f64, f64)> {
    let ((left, right), (bottom, top)) = match domain {
        GridDomain::Cartesian(bounds) => (bounds.real(), bounds.imag()),
        GridDomain::Polar(bounds) => (bounds.radius(), bounds.angle()),
    };

    let centre = |first: f64, last: f64, index: usize, count: usize| {
        let fraction = (index as f64 + 0.5) / count as f64;
        first + (last - first) * fraction
    };

    let mut points = Vec::with_capacity(width * height);

    for row in 0..height {
        let vertical = centre(top, bottom, row, height);

        for column in 0..width {
            let horizontal = centre(left, right, column, width);
            let point = match domain {
                GridDomain::Cartesian(_) => (horizontal, vertical),
                GridDomain::Polar(_) => {
                    let (radius, angle) = (horizontal, vertical);
                    (radius * angle.cos(), radius * angle.sin())
                }
            };

            points.push(point);
        }
    }

    points
}

/// Check both render paths against independently positioned samples. Widths
/// around the eight-sample batch boundary exercise full and partial batches.
/// Rendering the last strip first catches any dependence on earlier rows.
#[test]
fn full_image_and_out_of_order_strips_match_reference_pixel_centres() {
    for domain in [
        GridDomain::from(Domain::new((-1.0, 1.0), (-2.0, 2.0)).unwrap()),
        GridDomain::from(PolarDomain::new((0.0, 1.5), (-1.0, 2.0)).unwrap()),
    ] {
        for size in [(1, 1), (7, 2), (8, 6), (9, 7), (19, 11)] {
            let grid = Grid::new(domain.clone(), size).unwrap();
            let points = reference_pixel_centres(&domain, size);

            for expr in ["z", "1/z", "if(z, z^2, -1)"] {
                let mut evaluator = compile(expr);
                let expected: Vec<_> = evaluate_coordinates(&mut evaluator, &points)
                    .unwrap()
                    .into_iter()
                    .flat_map(phase_color)
                    .collect();

                let image = render_phase_rgb(&mut evaluator, domain.clone(), size).unwrap();

                assert_eq!(
                    image, expected,
                    "full image for {expr} over {domain:?} at {size:?}"
                );

                let mut output = vec![0; image.len()];

                for (i, strip) in output.chunks_mut(3 * grid.width() * 3).enumerate().rev() {
                    let start = 3 * i;
                    let end = (start + 3).min(grid.height());
                    render_phase_region(&mut evaluator, &grid, start..end, strip).unwrap();
                }

                assert_eq!(
                    output, expected,
                    "strips for {expr} over {domain:?} at {size:?}"
                );
            }
        }
    }
}

#[test]
fn invalid_regions_leave_the_buffer_untouched() {
    let domain = Domain::new((-1.0, 1.0), (-1.0, 1.0)).unwrap();
    let grid = Grid::new(domain.clone(), (4, 2)).unwrap();
    let mut evaluator = compile("z");
    let mut buffer = [42; 12];

    for rows in [2..3, grid.height()..1] {
        assert!(matches!(
            render_phase_region(&mut evaluator, &grid, rows, &mut buffer),
            Err(EvaluationError::InvalidRowRange { .. })
        ));
    }

    assert!(matches!(
        render_phase_region(&mut evaluator, &grid, 0..2, &mut buffer),
        Err(EvaluationError::InvalidBufferLength {
            expected: 24,
            actual: 12
        })
    ));

    let huge = Grid::new(domain, (usize::MAX, 2)).unwrap();
    assert!(matches!(
        render_phase_region(&mut evaluator, &huge, 0..1, &mut buffer),
        Err(EvaluationError::ImageTooLarge)
    ));

    assert_eq!(buffer, [42; 12]);

    render_phase_region(&mut evaluator, &grid, 2..2, &mut []).unwrap();
}

/// At height `H = usize::MAX`, the full RGB8 byte count overflows, but
/// the first and last rows each need only three bytes. Render both before
/// checking their colours so a colour mismatch cannot mask a range error.
///
/// The single column is centred at 0.5. For the identity function the outer
/// centres have imaginary coordinates ±(1 − 1/H), giving hues near ±63.435°.
#[test]
fn rendering_one_row_does_not_require_the_whole_image_to_fit() {
    let domain = Domain::new((0.0, 1.0), (-1.0, 1.0)).unwrap();
    let grid = Grid::new(domain, (1, usize::MAX)).unwrap();
    let mut evaluator = compile("z");

    // No expected channel is 42. Reset it between calls so the shared red
    // value of 240 cannot hide a missed write on the last row.
    let mut row = [42; 3];
    render_phase_region(&mut evaluator, &grid, 0..1, &mut row).unwrap();
    let top = row;

    row.fill(42);
    render_phase_region(
        &mut evaluator,
        &grid,
        grid.height() - 1..grid.height(),
        &mut row,
    )
    .unwrap();
    let bottom = row;

    assert_eq!(top, [240, 255, 0]);
    assert_eq!(bottom, [240, 0, 255]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_stream_matches_full_render_with_explicit_and_automatic_thread_limits() {
    use std::num::NonZeroUsize;

    use phase_core::execution::stream_phase_rgb;
    use symbolica::license::LicenseManager;

    for (domain, expr) in [
        (
            GridDomain::from(Domain::new((-1.0, 1.0), (-2.0, 2.0)).unwrap()),
            "1/z",
        ),
        (
            GridDomain::from(PolarDomain::new((0.0, 2.0), (-1.0, 1.0)).unwrap()),
            "if(z, z^2, -1)",
        ),
    ] {
        // Multiple strips, partial batches and an odd final row count.
        let size = (257, 347);
        let grid = Grid::new(domain.clone(), size).unwrap();
        let mut evaluator = compile(expr);
        let expected = render_phase_rgb(&mut evaluator, domain, size).unwrap();

        for threads in [NonZeroUsize::new(1), NonZeroUsize::new(4), None] {
            let mut actual = Vec::new();
            let used = stream_phase_rgb(&mut evaluator, &grid, threads, &mut actual).unwrap();

            let available = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
            let limit = threads.unwrap_or(available).min(available).get();

            assert_eq!(used, LicenseManager::max_threads(limit.min(3)));
            assert_eq!(actual, expected);
        }
    }
}

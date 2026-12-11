//! Single-threaded core benchmarks. Run with `just bench-native [size] [runs]`.

use std::{env, f64::consts::PI, hint::black_box, num::NonZeroUsize, time::Instant};

use phase_core::{
    evaluation::{
        Domain, EvaluationError, Evaluator, GridDomain, PolarDomain, build_evaluator,
        evaluate_rows, render_phase_rgb,
    },
    expressions::parse,
};

const EXPRESSIONS: [(&str, &str); 4] = [
    ("rational", "(z^3 + 1) / (z^3 - 1)"),
    ("polynomial", "z^5 + (2 + 3*𝑖)*z - 1"),
    ("transcendental", "exp(z) + sin(z)"),
    ("conditional", "if(z, z^2, -1)"),
];

fn compile(source: &str) -> Evaluator {
    build_evaluator(parse(source).unwrap(), &[parse("z").unwrap()], &[], &[]).unwrap()
}

fn measure<T>(runs: usize, mut task: impl FnMut() -> T) -> Vec<f64> {
    black_box(task());
    (0..runs)
        .map(|_| {
            let start = Instant::now();
            let result = black_box(task());
            let elapsed = start.elapsed().as_secs_f64() * 1_000.0;
            drop(result);
            elapsed
        })
        .collect()
}

fn report(workload: &str, domain: &str, stage: &str, size: usize, samples: &[f64]) {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let n = samples.len();
    let median = (sorted[(n - 1) / 2] + sorted[n / 2]) / 2.0;
    let mean = samples.iter().sum::<f64>() / n as f64;
    let sd = if n > 1 {
        let sum = samples.iter().map(|x| (x - mean).powi(2)).sum::<f64>();
        format!("{:.6}", (sum / (n - 1) as f64).sqrt())
    } else {
        String::new()
    };
    let throughput = if size > 0 {
        format!("{:.3}", (size as f64).powi(2) / (1_000.0 * median))
    } else {
        String::new()
    };
    print!("{workload},{domain},{stage},{size},{median:.6},{sd},{throughput}");
    for ms in samples {
        print!(",{ms:.6}");
    }
    println!();
}

fn setting(name: &str, default: usize) -> usize {
    match env::var(name) {
        Ok(value) => value
            .parse::<NonZeroUsize>()
            .unwrap_or_else(|_| {
                eprintln!("{name} must be a positive integer");
                std::process::exit(2);
            })
            .get(),
        Err(_) => default,
    }
}

fn main() {
    // Cargo also runs harness-free binaries during `cargo test --all-targets`.
    if !env::args_os().any(|arg| arg == "--bench") {
        return;
    }
    let size = setting("PHASE_BENCH_SIZE", 600);
    let runs = setting("PHASE_BENCH_RUNS", 5);
    let resolution = (size, size);
    let domains = [
        (
            "cartesian",
            GridDomain::from(Domain::new((-1.5, 1.5), (-1.5, 1.5)).unwrap()),
        ),
        (
            "polar",
            GridDomain::from(PolarDomain::new((0.0, 1.5), (-PI, PI)).unwrap()),
        ),
    ];

    print!("workload,domain,stage,size,median_ms,sample_sd_ms,msamples_per_sec");
    for i in 1..=runs {
        print!(",run_{i}_ms");
    }
    println!();

    for (name, source) in EXPRESSIONS {
        let times = measure(runs, || compile(black_box(source)));
        report(name, "", "compile", 0, &times);
        let mut evaluator = compile(source);
        for (kind, domain) in &domains {
            let times = measure(runs, || {
                evaluate_rows(&mut evaluator, domain.clone(), resolution, |row| {
                    black_box(row);
                    Ok::<_, EvaluationError>(())
                })
                .unwrap();
            });
            report(name, kind, "grid", size, &times);
            let times = measure(runs, || {
                render_phase_rgb(&mut evaluator, domain.clone(), resolution).unwrap()
            });
            report(name, kind, "rgb", size, &times);
        }
    }
}

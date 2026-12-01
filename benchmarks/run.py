"""Time the production Phase plugin in fresh Typst processes."""

import argparse
import csv
import random
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
EXPRESSIONS = {
    "rational": "(z^3 + 1) / (z^3 - 1)",
    "polynomial": "z^5 + (2 + 3*𝑖)*z - 1",
    "transcendental": "exp(z) + sin(z)",
}


def compile_workload(workload, pdf):
    command = ["typst", "compile", "--root", ".", "--creation-timestamp", "0"]
    if workload == "main.typ":
        command.append("main.typ")
    elif workload == "numeric-grid":
        command.append("benchmarks/numeric-grid.typ")
    else:
        command.extend(["--input", f"expr={EXPRESSIONS[workload]}", "benchmarks/portrait.typ"])
    start = time.perf_counter()
    subprocess.run([*command, pdf], cwd=ROOT, check=True)
    return (time.perf_counter() - start) * 1000


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    workloads = ["main.typ", *EXPRESSIONS, "numeric-grid"]
    parser.add_argument("--workloads", nargs="+", choices=workloads, default=workloads)
    parser.add_argument("--runs", type=int, default=5, help="measured compiles per workload")
    args = parser.parse_args()
    if args.runs < 1:
        parser.error("--runs must be positive")

    samples = {workload: [] for workload in args.workloads}
    rng = random.Random(42)
    with tempfile.TemporaryDirectory() as directory:
        pdf = Path(directory) / "portrait.pdf"
        for workload in samples:
            compile_workload(workload, pdf)
        for _ in range(args.runs):
            order = list(samples)
            rng.shuffle(order)
            for workload in order:
                samples[workload].append(compile_workload(workload, pdf))

    output = csv.writer(sys.stdout, lineterminator="\n")
    trials = [f"run_{i + 1}_ms" for i in range(args.runs)]
    output.writerow(["workload", "median_ms", "sample_sd_ms", "min_ms", "max_ms", *trials])
    for workload, times in samples.items():
        sd = f"{statistics.stdev(times):.2f}" if len(times) > 1 else ""
        output.writerow([
            workload, f"{statistics.median(times):.2f}", sd,
            f"{min(times):.2f}", f"{max(times):.2f}", *(f"{ms:.2f}" for ms in times),
        ])


if __name__ == "__main__":
    main()

use phase_core::{
    evaluation::{EvaluationError, Evaluator, build_evaluator},
    execution::evaluate_expression,
    expressions::parse,
    rendering::{phase_color, render_phase_region, render_phase_rgb},
    sampling::{Domain, Grid, GridDomain, PolarDomain},
};

fn compile(source: &str) -> Evaluator {
    build_evaluator(parse(source).unwrap(), &[parse("z").unwrap()], &[], &[]).unwrap()
}

#[test]
fn independently_rendered_strips_match_the_full_image_and_numerical_rows() {
    for domain in [
        GridDomain::from(Domain::new((-1.0, 1.0), (-2.0, 2.0)).unwrap()),
        GridDomain::from(PolarDomain::new((0.0, 1.5), (-1.0, 2.0)).unwrap()),
    ] {
        for size in [(1, 1), (7, 2), (8, 6), (9, 7), (19, 11)] {
            let grid = Grid::new(domain.clone(), size).unwrap();
            for expr in ["z", "1/z", "if(z, z^2, -1)"] {
                let mut evaluator = compile(expr);
                let numerical = evaluate_expression(&mut evaluator, domain.clone(), size).unwrap();
                let expected: Vec<_> = numerical
                    .into_iter()
                    .rev()
                    .flatten()
                    .flat_map(phase_color)
                    .collect();
                let image = render_phase_rgb(&mut evaluator, domain.clone(), size).unwrap();
                assert_eq!(image, expected);

                // Work backwards to catch accidental dependencies on earlier rows.
                let mut output = vec![0; image.len()];
                for (i, strip) in output.chunks_mut(3 * grid.width() * 3).enumerate().rev() {
                    let start = 3 * i;
                    let end = (start + 3).min(grid.height());
                    render_phase_region(&mut evaluator, &grid, start..end, strip).unwrap();
                }
                assert_eq!(output, expected);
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

#[test]
fn rendering_one_row_does_not_require_the_whole_image_to_fit() {
    let domain = Domain::new((0.0, 1.0), (-1.0, 1.0)).unwrap();
    let grid = Grid::new(domain, (1, usize::MAX)).unwrap();
    let mut evaluator = compile("z");
    let mut row = [0; 3];
    render_phase_region(&mut evaluator, &grid, 0..1, &mut row).unwrap();
    assert_eq!(row, [128, 255, 0]);
    render_phase_region(
        &mut evaluator,
        &grid,
        grid.height() - 1..grid.height(),
        &mut row,
    )
    .unwrap();
    assert_eq!(row, [128, 0, 255]);
}

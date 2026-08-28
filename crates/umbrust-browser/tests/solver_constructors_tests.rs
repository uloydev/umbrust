use std::time::Duration;
use umbrust_browser::solver::TurnstileSolver;

#[test]
fn test_turnstile_solver_constructors_and_defaults() {
    let s1 = TurnstileSolver::new();
    assert_eq!(s1.max_attempts, 15);
    assert_eq!(s1.poll_interval, Duration::from_millis(500));

    let s2 = TurnstileSolver::default();
    assert_eq!(s2.max_attempts, 15);
}

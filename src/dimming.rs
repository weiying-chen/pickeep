pub const fn phase_is_on(phase: u8, steps: u8, on_steps: u8) -> bool {
    if steps == 0 || on_steps == 0 {
        return false;
    }

    let effective_on_steps = if on_steps > steps { steps } else { on_steps };
    phase % steps < effective_on_steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_on_steps(steps: u8, on_steps: u8) -> usize {
        (0..steps)
            .filter(|phase| phase_is_on(*phase, steps, on_steps))
            .count()
    }

    #[test]
    fn half_duty_cycle() {
        assert_eq!(count_on_steps(2, 1), 1);
    }

    #[test]
    fn quarter_duty_cycle() {
        assert_eq!(count_on_steps(4, 1), 1);
    }

    #[test]
    fn eighth_duty_cycle() {
        assert_eq!(count_on_steps(8, 1), 1);
    }
}

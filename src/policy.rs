//! Integer-only severity decisions.
pub fn group_pass(
    severity: &str,
    threshold: u8,
    killed: usize,
    total: usize,
    complete: bool,
) -> bool {
    complete
        && killed * 100 >= total * usize::from(threshold)
        && (severity != "critical" || killed == total)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn high_aggregate_score_cannot_hide_critical_survivors() {
        assert!(group_pass("normal", 80, 97, 97, true));
        assert!(group_pass("high", 100, 1, 1, true));
        assert!(!group_pass("critical", 0, 0, 2, true));
    }
    #[test]
    fn incomplete_group_never_passes() {
        assert!(!group_pass("normal", 0, 0, 0, false));
    }
}

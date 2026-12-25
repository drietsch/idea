#![forbid(unsafe_code)]
//! Pure implementation verification boundary. No I/O, graph database, or
//! dynamic Lean source generation crosses the machine-extraction boundary.

/// Actual temporal learner checks equality of the selected roles only.
/// The caller derives requirement bits and equality from raw observations.
pub fn role_matches(
    require_actor: bool, require_action: bool, require_target: bool,
    actor_equal: bool, action_equal: bool, target_equal: bool,
) -> bool {
    (!require_actor || actor_equal)
        && (!require_action || action_equal)
        && (!require_target || target_equal)
}

/// A Boolean feedback label is compatible if and only if a prediction agrees.
pub fn feedback_matches(prediction: bool, observed: bool) -> bool {
    prediction == observed
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhaustive_role_truth_table() {
        for req in 0..8 {
            for eq in 0..8 {
                assert_eq!(
                    role_matches(req & 1 != 0, req & 2 != 0, req & 4 != 0,
                        eq & 1 != 0, eq & 2 != 0, eq & 4 != 0),
                    req & eq == req
                );
            }
        }
    }
    #[test]
    fn feedback_truth_table() {
        for x in [false,true] { for y in [false,true] {
            assert_eq!(feedback_matches(x,y), x==y);
        }}
    }
}

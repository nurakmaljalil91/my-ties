use uuid::Uuid;

use crate::error::{AppError, AppResult};

/// Canonicalizes an undirected pair of person IDs so `a < b`, rejecting self-loops.
pub fn canonical_undirected_pair(a: Uuid, b: Uuid) -> AppResult<(Uuid, Uuid)> {
    if a == b {
        return Err(AppError::validation(
            "A person cannot be linked to themselves.",
        ));
    }
    if a < b {
        Ok((a, b))
    } else {
        Ok((b, a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_unordered_pair_and_rejects_self_loop() {
        let low = Uuid::from_u128(1);
        let high = Uuid::from_u128(2);

        assert_eq!(canonical_undirected_pair(low, high).unwrap(), (low, high));
        assert_eq!(canonical_undirected_pair(high, low).unwrap(), (low, high));
        assert!(canonical_undirected_pair(low, low).is_err());
    }
}

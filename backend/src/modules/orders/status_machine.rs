//! The order lifecycle state machine — ARCHITECTURE.md section 8.1.
//!
//! ```text
//! pending ──► confirmed ──► processing ──► shipped ──► delivered ──► returned
//!    │            │             │             │
//!    └────────────┴─────────────┴──► cancelled
//! ```
//!
//! `returned → refunded` and `delivered → refunded` exist in the spec
//! diagram but are deliberately NOT direct status updates: money must
//! move first, so they are reachable only through the admin refund
//! flow (`AdminOrderService::refund`), never through the generic
//! status endpoint. Likewise a paid order can never be cancelled
//! directly — the status endpoint rejects it with 409 and points at
//! the refund endpoint.

use super::model::{
    ORDER_CANCELLED, ORDER_CONFIRMED, ORDER_DELIVERED, ORDER_PENDING, ORDER_PROCESSING,
    ORDER_REFUNDED, ORDER_RETURNED, ORDER_SHIPPED,
};

/// Every order status value the API accepts.
pub const ALL_STATUSES: [&str; 8] = [
    ORDER_PENDING,
    ORDER_CONFIRMED,
    ORDER_PROCESSING,
    ORDER_SHIPPED,
    ORDER_DELIVERED,
    ORDER_CANCELLED,
    ORDER_RETURNED,
    ORDER_REFUNDED,
];

/// Direct transitions an admin may perform through the status
/// endpoint. `refunded` never appears as a target here (refund flow
/// only); `cancelled` is listed but the service additionally rejects
/// cancelling a paid order with 409.
pub fn allowed_transitions(from: &str) -> &'static [&'static str] {
    match from {
        ORDER_PENDING => &[ORDER_CONFIRMED, ORDER_CANCELLED],
        ORDER_CONFIRMED => &[ORDER_PROCESSING, ORDER_CANCELLED],
        ORDER_PROCESSING => &[ORDER_SHIPPED, ORDER_CANCELLED],
        ORDER_SHIPPED => &[ORDER_DELIVERED, ORDER_RETURNED],
        ORDER_DELIVERED => &[ORDER_RETURNED],
        // returned: the only way forward is a refund (refund flow).
        // cancelled / refunded: terminal.
        _ => &[],
    }
}

pub fn can_transition(from: &str, to: &str) -> bool {
    from != to && allowed_transitions(from).contains(&to)
}

pub fn is_known_status(status: &str) -> bool {
    ALL_STATUSES.contains(&status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path_transitions() {
        assert!(can_transition(ORDER_PENDING, ORDER_CONFIRMED));
        assert!(can_transition(ORDER_CONFIRMED, ORDER_PROCESSING));
        assert!(can_transition(ORDER_PROCESSING, ORDER_SHIPPED));
        assert!(can_transition(ORDER_SHIPPED, ORDER_DELIVERED));
        assert!(can_transition(ORDER_DELIVERED, ORDER_RETURNED));
        assert!(can_transition(ORDER_SHIPPED, ORDER_RETURNED));
    }

    #[test]
    fn cancellable_states() {
        assert!(can_transition(ORDER_PENDING, ORDER_CANCELLED));
        assert!(can_transition(ORDER_CONFIRMED, ORDER_CANCELLED));
        assert!(can_transition(ORDER_PROCESSING, ORDER_CANCELLED));
        assert!(!can_transition(ORDER_SHIPPED, ORDER_CANCELLED));
        assert!(!can_transition(ORDER_DELIVERED, ORDER_CANCELLED));
    }

    #[test]
    fn refunded_is_never_a_direct_transition() {
        for from in ALL_STATUSES {
            assert!(
                !can_transition(from, ORDER_REFUNDED),
                "refunded must not be reachable from {from} via the status endpoint"
            );
        }
    }

    #[test]
    fn invalid_and_terminal_transitions() {
        assert!(!can_transition(ORDER_PENDING, ORDER_SHIPPED));
        assert!(!can_transition(ORDER_PENDING, ORDER_DELIVERED));
        assert!(!can_transition(ORDER_DELIVERED, ORDER_PENDING));
        assert!(!can_transition(ORDER_CANCELLED, ORDER_CONFIRMED));
        assert!(!can_transition(ORDER_REFUNDED, ORDER_PENDING));
        assert!(!can_transition(ORDER_RETURNED, ORDER_REFUNDED));
        assert!(!can_transition(ORDER_PENDING, ORDER_PENDING)); // no self-transitions
        assert!(!can_transition("bogus", ORDER_CONFIRMED));
        assert!(allowed_transitions(ORDER_CANCELLED).is_empty());
        assert!(allowed_transitions(ORDER_REFUNDED).is_empty());
        assert!(allowed_transitions(ORDER_RETURNED).is_empty());
    }

    #[test]
    fn known_statuses() {
        for s in ALL_STATUSES {
            assert!(is_known_status(s));
        }
        assert!(!is_known_status("bogus"));
    }
}

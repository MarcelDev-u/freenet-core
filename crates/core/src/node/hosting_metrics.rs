//! Cumulative counts for one node. Each counter is independent.

use std::sync::atomic::{AtomicU64, Ordering};

use freenet_stdlib::client_api::HostingStats;

use crate::message::{NeighborHostingMessage, NetMessage, NetMessageV1};

#[derive(Default)]
pub(crate) struct HostingMetrics {
    sent: AtomicU64,
    received: AtomicU64,
    proximity: AtomicU64,
}

impl HostingMetrics {
    /// Count one announcement when a peer queue accepts it.
    pub(crate) fn record_outbound(&self, msg: &NetMessage) {
        if matches!(
            msg,
            NetMessage::V1(NetMessageV1::NeighborHosting {
                message: NeighborHostingMessage::HostingAnnounce { .. }
            })
        ) {
            self.sent.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Count each accepted announcement once, regardless of the number of contracts.
    pub(crate) fn record_inbound(&self, msg: &NeighborHostingMessage) {
        if matches!(msg, NeighborHostingMessage::HostingAnnounce { .. }) {
            self.received.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Count one successful UPDATE send to a peer selected by the hosting map.
    pub(crate) fn record_forward(&self, via_proximity: bool) {
        if via_proximity {
            self.proximity.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub(crate) fn snapshot(&self, avg_neighbor_hosting_size: f32) -> HostingStats {
        HostingStats {
            hosting_announces_sent: self.sent.load(Ordering::Relaxed),
            hosting_announces_received: self.received.load(Ordering::Relaxed),
            updates_via_proximity: self.proximity.load(Ordering::Relaxed),
            // UPDATE routing no longer uses the subscription tree.
            updates_via_subscription: 0,
            // The hosting map compares full contract IDs. Short hashes cannot select a peer.
            false_positive_forwards: 0,
            avg_neighbor_hosting_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_announcements_and_their_replies_count() {
        let metrics = HostingMetrics::default();
        for message in [
            NeighborHostingMessage::HostingStateRequest,
            NeighborHostingMessage::HostingStateResponse { contracts: vec![] },
            NeighborHostingMessage::HostingAnnounce {
                added: vec![],
                removed: vec![],
                is_response: false,
            },
            NeighborHostingMessage::HostingAnnounce {
                added: vec![],
                removed: vec![],
                is_response: true,
            },
        ] {
            metrics.record_inbound(&message);
            metrics.record_outbound(&NetMessage::V1(NetMessageV1::NeighborHosting { message }));
        }
        let stats = metrics.snapshot(0.0);
        assert_eq!(stats.hosting_announces_sent, 2);
        assert_eq!(stats.hosting_announces_received, 2);
    }

    #[test]
    fn proximity_counts_are_cumulative_and_local_to_each_node() {
        let metrics = HostingMetrics::default();
        metrics.record_forward(false);
        metrics.record_forward(true);
        assert_eq!(metrics.snapshot(0.0).updates_via_proximity, 1);
        metrics.record_forward(true);
        let stats = metrics.snapshot(2.5);
        assert_eq!(stats.updates_via_proximity, 2);
        assert_eq!(stats.updates_via_subscription, 0);
        assert_eq!(stats.false_positive_forwards, 0);
        assert_eq!(stats.avg_neighbor_hosting_size, 2.5);
        assert_eq!(
            HostingMetrics::default()
                .snapshot(0.0)
                .updates_via_proximity,
            0
        );
    }
}

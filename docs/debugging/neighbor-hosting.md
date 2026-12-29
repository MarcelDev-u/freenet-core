# Read a neighbor hosting report

Send `NodeQuery::NeighborHostingInfo` over a native loopback connection to
a node in network mode. The node rejects requests from web apps and hosted
users. A local proxy can make remote clients appear local. Keep this query
private because it links peers to contracts.

The node reads its cache without polling peers. Set a timeout for older
nodes that can accept the query without sending a reply.

- A missing peer has no complete snapshot. An empty list means the cached
  view contains no contracts. A lost initial snapshot can leave a peer
  absent even if later digest checks match.
- Compare peer labels with `ConnectedPeers`. Contract hashes use the same
  32-bit function as interest discovery. Different contracts can share a
  hash. Use the full local key to identify a contract.
- Times are Unix seconds. A restored key has `hosted_since = 0` when its
  original hosting time is unknown. Peer update counts include announcements
  and full snapshots since connection. A disconnect removes the row.
- The average includes only reported peers. A report above the 4 MiB
  budget returns an error. Rows can change while the node reads the cache.

Node counters reset at startup. Sent announcements count peer queue entries.
Proximity forwards count accepted direct dispatches and eager broadcasts,
excluding targeted repairs. These counts do not confirm receipt. Subscription
forwards and hash collision forwards are zero because this path selects
advertised hosts by full contract ID.

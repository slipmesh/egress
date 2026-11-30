# egress

The egress agent of [slipmesh](https://github.com/slipmesh): a DaemonSet that resolves each
`Egress` list on the exit nodes it names and routes the result out through them.

## The `Egress` resource

`slipmesh.net/v1alpha1`, cluster-scoped, one per list. [`deploy/egress-crd.yaml`](deploy/egress-crd.yaml)
is its CRD, as `egress crd egress` prints it; a test fails when the two differ, so after a change to the
types, write it again:

```bash
cargo run -- crd egress > deploy/egress-crd.yaml
```

[`docs/example/egress.yaml`](docs/example/egress.yaml) is a list with every field:

- `nodes`: the exit nodes, by `Node` name;
- `ttl`: seconds an answer holds, 86400 when left out;
- `install`: off, the list is counted and the kernel left alone;
- `include` and `exclude`: one kind per source, `asns`, `prefixes`, `country` or `hostnames`;
  `label` keeps a source's networks from merging with another label's, and `ttl` overrides how
  long its answers hold.

## Resolving a list

Each source is asked as one query per AS number, country or host name, or one for its literal
prefixes; both families are kept. AS numbers and countries go to
[RIPEstat](https://stat.ripe.net/docs/data-api/), host names to the system's resolver. A source's
own `ttl` is how long each of its answers holds; without one, a RIPEstat or literal answer holds for
`spec.ttl`, and a host's for its records' shortest TTL, at most `spec.ttl` and at least 60 s. The
answers merge within their label, and every network of `exclude` is cut out of them.

Every node's endpoint is cut out too, so no list routes the mesh's own tunnels. The endpoints come
from the `Mesh` called `mesh`, which `slipmesh manifest` writes; its CRD is
[`deploy/mesh-crd.yaml`](deploy/mesh-crd.yaml), as `egress crd mesh` prints it. Without that object,
or with an endpoint failing to look up, the resolve fails; while the `Mesh` cannot be read, nothing
resolves.

A failed query is asked again, up to six attempts. The resolve fails when a query
has given up, and so do a host with no address and a list with nothing left; the other queries'
answers are kept.

The router daemon of the Talos extensions keeps an IPv4-only copy of this resolver for format
version 1; a defect found in one copy is checked against the other.

## Running the agent

```bash
kubectl apply -f deploy/egress-crd.yaml -f deploy/mesh-crd.yaml -f deploy/daemonset.yaml
slipmesh manifest --in <files> | kubectl apply -f -
```

[`deploy/daemonset.yaml`](deploy/daemonset.yaml) runs `egress run` on every node, in
`kube-system`, with its ServiceAccount and RBAC. A pod resolves each `Egress` that names its node,
`NODE_NAME` through the Downward API. Each answer is asked again once its lifetime is over; a
changed `spec` starts the list anew; after a query gives up, the list is tried again 3 min later.

After every resolve the node applies its own entry of `status.nodes`, with the field manager
`egress/<node>`: `resolvedAt` of the last good resolve, the prefix count per family, the `Resolved`
condition and `sources`, one item per source, which is next asked at its `resolvedAt` plus its
`ttl`. A list that stops naming the node loses that entry.

`--metrics <address:port>` is where `/metrics` is served; the DaemonSet gives `status.hostIP` and
port 9478. The series are `slipmesh_egress_prefixes{egress,family}`,
`slipmesh_egress_last_resolve_timestamp_seconds{egress}` and
`slipmesh_egress_resolve_errors_total{egress}`.

### Routes

A list with `install` on has its networks routed out of the node. Every such list of a node shares
one table and one protocol, the node's annotations `slipmesh.net/route_table.egress` (a number, or
`main`) and `slipmesh.net/route_proto_id.egress`; while either is missing or malformed, the agent
logs an error and installs nothing. Each route leaves through the gateway and link of its family's default route
in `main`, with metric 16, below BIRD's 32, and on-link when it has a gateway, so BIRD learns it
even where the gateway is on no connected network; a family without a default route gets no routes.
The routes are reconciled after every resolve, change of a list or the annotations, and change to the
kernel's links, routes or addresses.

A failed resolve leaves the routes, and none is deleted until every installing list has resolved
once since the start or its last change; routes found under the table and protocol at the start
are kept until then. A table or protocol changed or removed while the agent runs deletes the routes
under the old one; one changed while it is stopped leaves them. Stopping the agent leaves the routes.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo deny --locked check licenses bans sources
```

CI runs the same on every pull request and push to `main` and `release-*`, for the x86-64 and arm64
musl targets, and checks the CRDs, the example and the DaemonSet against a throwaway cluster.
Code style: [docs/CODESTYLE.md](docs/CODESTYLE.md).

## Release

1. Run the Release PR workflow under Actions, with a version or none to take it from the commits
   since the last tag. It opens `chore: release vX.Y.Z`, which bumps `Cargo.toml` and
   `Cargo.lock`, pins `deploy/daemonset.yaml`'s image to `vX.Y.Z` and regenerates `CHANGELOG.md`.
2. Merging that pull request builds `ghcr.io/slipmesh/egress:sha-<commit>`, tags it `vX.Y.Z`, tags
   the commit and creates a GitHub Release with both CRDs and the DaemonSet, its image pinned to
   `vX.Y.Z`, attached.

## License

MIT or Apache-2.0, at your option - see [`LICENSE-MIT`](./LICENSE-MIT) and
[`LICENSE-APACHE`](./LICENSE-APACHE). The image carries the licenses and notices of what is linked
into the binary in `/usr/share/licenses/egress/`, rendered with
[cargo-about](https://embarkstudios.github.io/cargo-about/) from [`about.toml`](about.toml) and
[`about.hbs`](about.hbs).

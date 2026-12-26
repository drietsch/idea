# Public snapshot defense-in-depth (implemented)

Existing snapshot_export_public_seed logically excludes current exact A9r
private catalogue and A9s private index/identity keys because none of them
match the positive reviewed source/world/doc or older typed-key allowlist.
It also rejects any dangling evidence link. It rebuilds a fresh logical
public graph rather than copying the private graph. The current immutable
public v7j release is unaffected.

Previously the exporter did not reject stale private source/index sibling
directories on a destination whose logical DB contains only the reviewed
public lexical prior. It never copies such companions, but later broad
whole-directory packaging could inadvertently include them. This implemented
change in `snapshot.rs` explicitly denies known private kinds/namespaces independent
of a coincidental allowed key and fails closed before opening the destination,
before logical append and after cold verification if either exact sibling
.a9r-fragments-private or .a9s-fragment-index-private exists or cannot be
safely checked. fs::symlink_metadata detects even a broken symlink. No
deletion, move or modification of private content is performed. Public
publication still requires explicit exact companion whitelist and independent
review; this does not defend against an uncooperative privileged filesystem
writer racing the entire export/archive.

Synthetic tests check exact private kinds/namespaces and misleading allowed
keys, safe old keys, missing sibling, directory, regular file and broken
symlink cases, private contents untouched. They create only a fresh
temporary authored directory and tiny invented file; no actual graph,
corpus, private index or publication access. The final source passes the locked compilation check; native execution is
reported separately in the A9s application results. The existing public v7j
release remains unchanged.

# Elle Plugins

Dynamically-loaded Rust libraries that extend [Elle](https://github.com/elle-lisp/elle)
with additional primitives.

Plugins use the **stable `elle-plugin` ABI** — they can be compiled
independently from elle and loaded at runtime. Stable does not mean
unversioned: a plugin resolves API functions by name, and a name carries no
argument list, so `elle-plugin` advertises an `ABI_VERSION` and a plugin
refuses to load into a host that speaks a different one. Rebuild the plugins
whenever that version moves.

## Building

### As a submodule of elle (recommended)

This repo is available as a git submodule at `plugins/` in the elle repo.
From the elle root:

```bash
git submodule update --init plugins
make plugins          # portable plugins (no system deps)
make plugins-all      # all plugins (requires vulkan, wayland, egui libs)
```

This places `.so` files in elle's `target/release/`, where the `plugin/`
import prefix looks. You can also use `make` directly from the submodule
directory — the Makefile detects the parent elle repo and sets
`--target-dir` automatically.

### Standalone

```bash
cargo build --release                    # all plugins
cargo build --release -p elle-crypto     # single plugin
```

When built standalone, `.so` files land in `target/release/` within this
repo. Elle won't find them via the `plugin/` prefix unless you either
move them to elle's `target/release/` or point elle at them:

```bash
elle --path=/path/to/plugins/target/release
```

### Reclaiming disk

```bash
make space
```

This deletes cargo's intermediate files from the directory the Makefile
builds into: `deps/`, `build/`, `incremental/`, `.fingerprint/` and
`examples/` under each of `debug/`, `release/` and `ci/`. The built `.so`
files stay where elle loads them. The directory is elle's `target/` when this
repo is a submodule, and this repo's `target/` when it stands alone. Pass
`TARGET_ROOT=dir` to prune another directory. The next build compiles every
dependency again.

## Plugins

| Plugin | Description |
|--------|-------------|
| `elle-arrow` | Apache Arrow columnar data |
| `elle-crypto` | SHA-2 hashing and HMAC |
| `elle-csv` | CSV reading and writing |
| `elle-egui` | Immediate-mode GUI |
| `elle-hash` | Universal hashing (SHA-3, BLAKE3, CRC32, etc.) |
| `elle-image` | Image processing |
| `elle-jiff` | Date/time operations |
| `elle-markdown` | CommonMark rendered to HTML |
| `elle-mqtt` | MQTT client |
| `elle-msgpack` | MessagePack serialization |
| `elle-oxigraph` | RDF triple store |
| `elle-polars` | DataFrames (Polars) |
| `elle-protobuf` | Protocol Buffers |
| `elle-random` | Pseudo-random numbers |
| `elle-regex` | Regular expressions |
| `elle-selkie` | Mermaid diagram rendering |
| `elle-sixel` | Sixel images from RGB or RGBA pixels |
| `elle-svg` | SVG generation |
| `elle-syn` | Rust source parsing |
| `elle-tls` | TLS client/server (rustls) |
| `elle-toml` | TOML parsing |
| `elle-tokens` | Text counted, encoded and decoded in BPE tokens (tiktoken) |
| `elle-tree-sitter` | Multi-language parsing |
| `elle-vulkan` | Vulkan GPU compute |
| `elle-wayland` | Wayland compositor interaction |
| `elle-xml` | XML parsing |
| `elle-yaml` | YAML parsing |

## Writing a new plugin

See the [elle docs](https://github.com/elle-lisp/elle/blob/main/docs/cookbook/plugins.md)
for a step-by-step guide.

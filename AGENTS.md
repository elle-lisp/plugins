# plugins

Dynamically-loaded Rust libraries that extend Elle with additional primitives.

## Responsibility

Provide optional functionality via `.so` cdylib crates that:
- Depend on `elle-plugin` (not `elle`) for ABI stability
- Register primitives via the stable plugin ABI
- Can be compiled and loaded independently from elle

## Stable plugin ABI

Plugins depend on the `elle-plugin` crate, which provides:
- `ElleValue` — opaque 16-byte type (same layout as elle's `Value`)
- `ElleApiLoader` — named function lookup (like `vkGetInstanceProcAddr`)
- `Api` — resolved function pointer cache for constructors/accessors
- `EllePrimDef` — primitive metadata (C-compatible)
- `define_plugin!` — generates `elle_plugin_init` entry point

The ABI contract is a single resolve function. Plugins look up what they
need by name at init time. Adding API functions to elle never breaks
existing plugins.

### Plugin init protocol

1. Elle loads the `.so` via `libloading` with `RTLD_GLOBAL`
2. Calls `elle_plugin_init(loader, ctx)` — the plugin's exported symbol
3. Plugin calls `Api::load(loader)` to resolve all API function pointers
4. Plugin registers its primitives via `ctx.register()`
5. Elle converts collected `EllePrimDef`s to internal `PrimitiveDef`s
6. The plugin's primitives are dispatched through an address-keyed table

### Writing a plugin

Every primitive takes an opaque per-call `ctx` as its first argument and
passes it, unchanged, into any allocating constructor so the result lands
in the call's region on the call's heap. A method that reads or writes a
*name* takes `ctx` for a second reason: a symbol or keyword is a bare hash,
and the spelling behind it lives in the calling instance's memo, which `ctx`
is the way to reach. That covers `keyword`, `get_keyword_name`,
`get_struct_key`, `struct_entries`, and `kw_name`.

A helper that calls any of these therefore takes `ctx` too — by convention as
its first parameter, matching the primitives.

```rust
use elle_plugin::{ElleCtx, ElleResult, ElleValue, EllePrimDef, SIG_OK};

elle_plugin::define_plugin!("myplugin/", &PRIMITIVES);

extern "C" fn prim_hello(ctx: *mut ElleCtx, args: *const ElleValue, nargs: usize) -> ElleResult {
    let a = api();
    a.ok(a.string(ctx, "hello"))
}

static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact("myplugin/hello", prim_hello, SIG_OK, 0,
        "Say hello.", "myplugin", "(myplugin/hello)"),
];
```

```toml
# Cargo.toml
[dependencies]
elle-plugin = { path = "../../elle-plugin" }  # NOT elle
```

### Keywords

A plugin pre-registers no keyword. A keyword is the 64-bit hash of its name,
so a plugin needs no table to make a keyword or to compare two. Only the
spelling needs a table. Each Elle instance keeps a memo from hash to name, and
the host's `VOCABULARY` holds the names that the elle binary itself spells. A
plugin's names are in neither, so the instance learns them at these points:

| When | What the instance learns |
|------|--------------------------|
| the plugin loads | the name of each primitive, and the key of each export (`:encode` for `sixel/encode`) |
| `a.keyword(ctx, name)` | the keyword's name |
| `a.build_struct(ctx, fields)` | the name of each key |
| `a.err(ctx, kind, msg)` and `a.error(ctx, kind, msg)` | the kind, which becomes the error's `:error` keyword |
| `a.external(ctx, name, data)` | the type name, which `type-of` answers as a keyword |

Each of these takes `ctx`, because `ctx` carries the calling instance's memo.
A keyword that the plugin only reads needs no step. Its spelling came from
source text, and the reader learned it there. `a.get_struct_field(v, "colors")`
and `a.kw_intern("colors")` hash the name and record nothing. Read a spelling
back with `a.get_keyword_name(ctx, v)` or `a.struct_entries(ctx, v)`.
[The symbol design](https://github.com/elle-lisp/elle/blob/main/docs/impl/symbol.md)
owns the full rules.

## Available plugins

| Plugin | Purpose |
|--------|---------|
| `arrow/` | Apache Arrow columnar data and Parquet |
| `crypto/` | SHA-2 hashing, HMAC, HKDF, Ed25519 and ML-DSA signatures, X25519 key agreement, ML-KEM key encapsulation, XChaCha20-Poly1305 and AES-256-GCM encryption |
| `csv/` | CSV parsing and serialization |
| `egui/` | Immediate-mode GUI via egui |
| `hash/` | Universal hashing (MD5, SHA-1/2/3, BLAKE2/3, CRC32, xxHash) |
| `jiff/` | Date/time operations |
| `markdown/` | CommonMark rendered to HTML |
| `mqtt/` | MQTT packet codec |
| `msgpack/` | MessagePack serialization |
| `oxigraph/` | RDF quad store with SPARQL |
| `plotters/` | Data visualization (line, scatter, bar, area, histogram) |
| `polars/` | Polars DataFrame operations |
| `protobuf/` | Protocol Buffers |
| `random/` | Random number generation |
| `regex/` | Regular expression matching |
| `selkie/` | Mermaid diagram rendering |
| `sixel/` | RGB and RGBA pixels encoded as a sixel image |
| `syn/` | Rust syntax parsing |
| `tls/` | TLS client and server via rustls |
| `toml/` | TOML parsing and serialization |
| `tokens/` | Text counted, encoded and decoded in BPE tokens (tiktoken) |
| `tree-sitter/` | Multi-language parsing |
| `vulkan/` | Vulkan GPU compute |
| `wayland/` | Wayland compositor interaction |
| `xml/` | XML parsing and serialization |
| `yaml/` | YAML parsing and serialization |

## Invariants

1. **Plugins are never unloaded.** The library handle is leaked.
2. **Plugins depend on `elle-plugin`, not `elle`.** This enables independent compilation.
3. **ABI is stable.** Plugins compiled against one elle version work with future versions.
4. **A keyword is a hash, and its spelling lives in the calling instance's
   memo.** No table is global. A plugin's spellings reach the memo through
   `ctx` (see [Keywords](#keywords)).
5. **Clippy warnings are CI errors.** The clippy job runs
   `cargo clippy --workspace -- -D warnings`. Any warning — deprecation,
   dead code, unused import, etc. — fails the build. Fix all warnings
   before merging.

## Dependents

- `src/plugin.rs` — plugin loading infrastructure
- `src/plugin_api.rs` — stable ABI function implementations
- `src/main.rs` — loads plugins via `import` primitive
- Elle code — via `(import "plugin/name")`

## Files

| Directory | Purpose |
|-----------|---------|
| `arrow/` | Apache Arrow columnar data |
| `crypto/` | SHA-2 hashing, HMAC, HKDF, Ed25519 and ML-DSA signatures, X25519 key agreement, ML-KEM key encapsulation, XChaCha20-Poly1305 and AES-256-GCM encryption |
| `csv/` | CSV parsing |
| `egui/` | Immediate-mode GUI |
| `hash/` | Universal hashing |
| `image/` | Image processing |
| `jiff/` | Date/time |
| `markdown/` | Markdown to HTML |
| `mqtt/` | MQTT codec |
| `msgpack/` | MessagePack |
| `oxigraph/` | RDF store |
| `plotters/` | Data visualization |
| `polars/` | DataFrames |
| `protobuf/` | Protocol Buffers |
| `random/` | RNG |
| `regex/` | Regular expressions |
| `selkie/` | Mermaid rendering |
| `sixel/` | Sixel images |
| `svg/` | SVG generation |
| `syn/` | Rust parsing |
| `tls/` | TLS |
| `toml/` | TOML |
| `tokens/` | BPE tokens |
| `tree-sitter/` | Multi-language parsing |
| `vulkan/` | GPU compute |
| `wayland/` | Wayland compositor |
| `xml/` | XML |
| `yaml/` | YAML |

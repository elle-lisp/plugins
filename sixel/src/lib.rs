// audited: 2026-12-04
//! The sixel plugin: RGB or RGBA pixels encoded as a sixel image.
//!
//! `sixel/encode` checks its arguments, widens RGB to RGBA, and hands the
//! buffer to icy_sixel. The contract, the options and the error kinds are in
//! README.md.

use elle_plugin::{ElleCtx, EllePrimDef, ElleResult, ElleValue, SIG_ERROR};
use icy_sixel::{EncodeOptions, SixelImage};

elle_plugin::define_plugin!("sixel/", &PRIMITIVES);

/// An argument the primitive refuses: the error's kind and its message.
struct Refusal {
    kind: &'static str,
    message: String,
}

impl Refusal {
    fn new(kind: &'static str, message: impl Into<String>) -> Self {
        Refusal {
            kind,
            message: format!("sixel/encode: {}", message.into()),
        }
    }
}

/// A dimension: an integer of at least 1.
fn dimension(v: ElleValue, name: &str) -> Result<usize, Refusal> {
    let a = api();
    let n = a
        .get_int(v)
        .ok_or_else(|| Refusal::new("type-error", format!("{name} must be an integer")))?;
    usize::try_from(n)
        .ok()
        .filter(|&n| n >= 1)
        .ok_or_else(|| Refusal::new("range-error", format!("{name} must be at least 1, got {n}")))
}

/// The pixels as RGBA, widened from RGB when the length says RGB.
fn rgba(v: ElleValue, width: usize, height: usize) -> Result<Vec<u8>, Refusal> {
    let a = api();
    let bytes = a
        .get_bytes(v)
        .ok_or_else(|| Refusal::new("type-error", "pixels must be bytes or @bytes"))?;
    let count = width.checked_mul(height);
    let layout = |channels: usize| count.and_then(|n| n.checked_mul(channels));
    if layout(4) == Some(bytes.len()) {
        Ok(bytes.to_vec())
    } else if layout(3) == Some(bytes.len()) {
        let mut out = Vec::with_capacity(bytes.len() / 3 * 4);
        for px in bytes.chunks_exact(3) {
            out.extend_from_slice(px);
            out.push(255);
        }
        Ok(out)
    } else {
        Err(Refusal::new(
            "range-error",
            format!(
                "{} bytes of pixels fit neither {width}×{height} RGB nor RGBA",
                bytes.len()
            ),
        ))
    }
}

/// The encoder options an opts struct names, over the defaults.
fn options(ctx: *mut ElleCtx, v: ElleValue) -> Result<EncodeOptions, Refusal> {
    let a = api();
    if !a.check_struct(v) {
        return Err(Refusal::new("type-error", "opts must be a struct"));
    }
    let entries = a.struct_entries(ctx, v);
    if Some(entries.len()) != a.get_struct_len(v) {
        return Err(Refusal::new(
            "value-error",
            "every key of opts must be a keyword",
        ));
    }
    let mut opts = EncodeOptions::default();
    for (key, val) in entries {
        match key {
            "colors" => {
                let n = a
                    .get_int(val)
                    .ok_or_else(|| Refusal::new("type-error", ":colors must be an integer"))?;
                opts.max_colors = u16::try_from(n)
                    .ok()
                    .filter(|n| (2..=256).contains(n))
                    .ok_or_else(|| {
                        Refusal::new("range-error", format!(":colors must be 2 to 256, got {n}"))
                    })?;
            }
            "diffusion" => {
                let f = a
                    .get_int(val)
                    .map(|n| n as f64)
                    .or_else(|| a.get_float(val))
                    .ok_or_else(|| Refusal::new("type-error", ":diffusion must be a number"))?;
                if !(0.0..=1.0).contains(&f) {
                    return Err(Refusal::new(
                        "range-error",
                        format!(":diffusion must be 0.0 to 1.0, got {f}"),
                    ));
                }
                opts.diffusion = f as f32;
            }
            other => {
                return Err(Refusal::new(
                    "value-error",
                    format!("unknown option :{other}; the options are :colors and :diffusion"),
                ))
            }
        }
    }
    Ok(opts)
}

fn encode(ctx: *mut ElleCtx, args: &[ElleValue]) -> Result<String, Refusal> {
    let width = dimension(args[0], "width")?;
    let height = dimension(args[1], "height")?;
    let pixels = rgba(args[2], width, height)?;
    let opts = match args.get(3) {
        Some(&v) => options(ctx, v)?,
        None => EncodeOptions::default(),
    };
    SixelImage::from_rgba(pixels, width, height)
        .encode_with(&opts)
        .map_err(|e| Refusal::new("sixel-error", e.to_string()))
}

extern "C" fn prim_encode(ctx: *mut ElleCtx, args: *const ElleValue, nargs: usize) -> ElleResult {
    let a = api();
    let args = unsafe { a.args(args, nargs) };
    match encode(ctx, args) {
        Ok(s) => a.ok(a.string(ctx, &s)),
        Err(r) => a.err(ctx, r.kind, &r.message),
    }
}

static PRIMITIVES: &[EllePrimDef] = &[EllePrimDef::range(
    "sixel/encode",
    prim_encode,
    SIG_ERROR,
    3,
    4,
    "Encode width × height pixels, RGB or RGBA bytes, as a sixel string. \
     opts may set :colors (2-256) and :diffusion (0.0-1.0).",
    "sixel",
    "(sixel/encode 2 1 b[255 0 0 0 0 255] {:diffusion 0})",
)];

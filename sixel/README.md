# elle-sixel

<!-- audited: 2026-12-04 -->

A sixel plugin for Elle: it encodes a buffer of RGB or RGBA pixels as a sixel
image that a terminal draws in place. The encoder is
[icy_sixel](https://crates.io/crates/icy_sixel), which is pure Rust and needs
no C library.

## Building

Built as part of the workspace:

```sh
cargo build --release -p elle-sixel
```

Produces `target/release/libelle_sixel.so`.

## Usage

```lisp
(def sixel (import "plugin/sixel"))

## A 2×1 image: one red pixel, one blue pixel.
(print (sixel:encode 2 1 b[255 0 0  0 0 255]))
```

## Primitives

| Name | Arguments | Output |
|------|-----------|--------|
| `sixel/encode` | width, height, pixels, optional opts | string |

`sixel/encode` answers the whole sixel sequence as a string. The string
starts with the device control string introducer `ESC P` and ends with the
string terminator `ESC \`. Print it to a terminal that draws sixel.

### Pixels

`pixels` is bytes or @bytes, in rows from the top, each row from the left.
The length of `pixels` sets the layout:

| Length | Layout |
|--------|--------|
| width × height × 3 | RGB, one byte for each channel |
| width × height × 4 | RGBA, one byte for each channel |

An RGBA pixel with alpha below 128 draws nothing, and the terminal's
background shows through. Every other pixel is opaque.

### Options

`opts` is a struct. Every key is optional.

| Key | Value | Default | Effect |
|-----|-------|---------|--------|
| `:colors` | integer, 2 to 256 | 256 | the largest palette the encoder may use |
| `:diffusion` | number, 0.0 to 1.0 | 0.875 | the strength of Floyd–Steinberg dithering |

Set `:diffusion` to 0 for a chart or a diagram. Dithering smooths the
gradients of a photograph, but it puts noise on the flat colors and the
thin lines of a chart.

### Errors

| Kind | Cause |
|------|-------|
| `:type-error` | width or height is not an integer, pixels is not bytes, opts is not a struct, or an option has the wrong type |
| `:range-error` | width or height is below 1, the length of pixels fits neither layout, or an option is out of its range |
| `:value-error` | opts holds a key that the table above does not name |
| `:sixel-error` | the encoder refused the image, for example an image wider than 1,000,000 pixels |

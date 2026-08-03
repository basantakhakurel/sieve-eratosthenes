# Sieve of Eratosthenes

A small Rust program that runs the Sieve of Eratosthenes up to `N` and renders
the result as a glowing SVG: every prime `p` draws a chain of arcs connecting
its multiples, alternating above and below a baseline of numbers. 
The output is generative art built entirely from the sieve.

![desktop wallpaper](output/sieve_wave.png)

## How it works

- Numbers `1..=N` sit on a number line, spaced evenly. Prime numbers glow white;
  composites are small dim dots.
- For each prime `p`, an arc connects every multiple of `p`
  (`p → 2p → 3p → ...`), alternating curve direction.
- Small primes are drawn last (thin, warm, crisp, foreground); large primes
  are drawn first (thick, cool, hazy, background)
- Neon look is obtained by drawing arcs twice.

## Build

```sh
cargo build --release
```

## Usage

```sh
./target/release/sieve-eratosthenes [max_num] [orientation] [canvas_w] [canvas_h]
```

| Arg           | Default      | Meaning                                                                  |
|---------------|--------------|--------------------------------------------------------------------------|
| `max_num`     | `100`        | Sieve up to this number.                                                 |
| `orientation` | `landscape`  | `landscape`, `portrait`, or `bloom`.                                     |
| `canvas_w/h`  | content size | Optional canvas in SVG units (≈ px). Content centered inside.            |


Output always goes to `output/sieve_wave.svg` (the directory is created if
missing).

## Orientations

- **`landscape`** *(default)* For desktop wallpapers.
- **`portrait`** — Same as landscape but rotated.
- **`bloom`** — two mirrored tapers meeting in the vertical center.


## Converting to PNG

The program only writes SVG. Rasterize with any SVG renderer, e.g.
[`rsvg-convert`](https://gitlab.gnome.org/GNOME/librsvg):

```sh
# scale up by a zoom factor (good for landscape, where canvas size == content size)
rsvg-convert -z 4 -o output/sieve_wave.png output/sieve_wave.svg

# straight to an exact pixel size (good if canvas_w/canvas_h are provided)
rsvg-convert -o output/sieve_wave.png output/sieve_wave.svg
```

## Examples

```sh
# Desktop wallpaper
./target/release/sieve-eratosthenes 200

# Phone wallpaper for a 1170x2532 screen
./target/release/sieve-eratosthenes 90 portrait 1170 2532

# Phone wallpaper (bloom)
./target/release/sieve-eratosthenes 72 bloom 1170 2532
```

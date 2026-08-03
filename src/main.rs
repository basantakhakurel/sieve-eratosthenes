// Making Sieve of Eratosthenes to visualize Prime Numbers
// Writes svg output
// Wallpapers for Desktop and Mobile Devices
// Basanta Khakurel
// 2026-08-03
// CSee README.md for instructions and examples
use std::env;
use std::fs::File;
use std::io::Write;

// colors
fn hsl_to_hex(h: f32, s: f32, l: f32) -> String {
    let h = h.rem_euclid(360.0) / 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let (r1, g1, b1) = match (h * 6.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let r = ((r1 + m) * 255.0).round() as u8;
    let g = ((g1 + m) * 255.0).round() as u8;
    let b = ((b1 + m) * 255.0).round() as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

// Different orientation for different devices
// Landscape - standard for desktop screens
// Portrait - flipped Landscape
// Bloom - Two of them converging in the middle
enum Orientation {
    Landscape,
    Portrait,
    Bloom,
}

// main function
fn main() -> std::io::Result<()> {
    // collect command line arguments
    let args: Vec<String> = env::args().collect();
    let max_num: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(100);
    let orientation = match args.get(2).map(String::as_str) {
        Some("portrait") => Orientation::Portrait,
        Some("bloom") => Orientation::Bloom,
        _ => Orientation::Landscape,
    };

    let canvas_override: Option<(f32, f32)> = match (args.get(3), args.get(4)) {
        (Some(w), Some(h)) => match (w.parse().ok(), h.parse().ok()) {
            (Some(w), Some(h)) => Some((w, h)),
            _ => None,
        },
        _ => None,
    };

    let spacing = 15.0f32;
    let margin = 60.0f32;
    let pad = 70.0f32;

    let mut is_prime = vec![true; max_num + 1];
    is_prime[0] = false;
    if max_num > 0 {
        is_prime[1] = false;
    }
    for p in 2..=max_num {
        if is_prime[p] {
            let mut m = p * 2;
            while m <= max_num {
                is_prime[m] = false;
                m += p;
            }
        }
    }

    // Ascending prime list drives color + weight assignment
    let primes: Vec<usize> = (2..=max_num).filter(|&i| is_prime[i]).collect();
    let last_drawable_idx = primes.iter().rposition(|&p| p * 2 <= max_num).unwrap_or(0);
    let rank_denom = last_drawable_idx.max(1) as f32;
    let prime_style: Vec<(usize, String, String, f32)> = primes
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let frac = (i as f32 / rank_denom).min(1.0);
            let hue = -15.0 + frac * 345.0;
            let sat = 0.82;
            let hue_dist = ((hue - 60.0 + 180.0).rem_euclid(360.0) - 180.0).abs();
            let light = 0.52 + 0.14 * (hue_dist / 180.0);
            let core = hsl_to_hex(hue, sat, light);
            let glow = hsl_to_hex(hue, sat, (light + 0.20).min(0.88));
            (p, core, glow, frac)
        })
        .collect();

    let max_radius = primes
        .iter()
        .rev()
        .find(|&&p| p * 2 <= max_num)
        .map(|&p| (p as f32 * spacing) / 2.0)
        .unwrap_or(0.0);

    let mut glow_layer = String::new();
    let mut core_layer = String::new();
    let mut nodes_glow = String::new();
    let mut nodes_core = String::new();

    let mut draw_sequence = |pos_to_coord: &dyn Fn(usize) -> f32, cross: f32, horizontal: bool| {
        for (p, core_color, glow_color, frac) in prime_style.iter().rev() {
            let p = *p;
            let radius = (p as f32 * spacing) / 2.0;
            let core_width = 0.9 + 2.6 * frac;
            let core_opacity = 0.70 + 0.28 * (1.0 - frac);
            let glow_width = core_width * 2.8;
            let glow_opacity = 0.35 + 0.20 * frac;

            let mut current = p;
            while current + p <= max_num {
                let next = current + p;
                let c1 = pos_to_coord(current);
                let c2 = pos_to_coord(next);
                let sweep = if (current / p) % 2 == 1 { 1 } else { 0 };

                let d = if horizontal {
                    format!(
                        "M {c1:.1} {cross:.1} A {radius:.1} {radius:.1} 0 0 {sweep} {c2:.1} {cross:.1}"
                    )
                } else {
                    format!(
                        "M {cross:.1} {c1:.1} A {radius:.1} {radius:.1} 0 0 {sweep} {cross:.1} {c2:.1}"
                    )
                };

                glow_layer.push_str(&format!(
                    "    <path d=\"{d}\" fill=\"none\" stroke=\"{glow_color}\" stroke-width=\"{glow_width:.2}\" stroke-opacity=\"{glow_opacity:.2}\" stroke-linecap=\"round\" />\n"
                ));
                core_layer.push_str(&format!(
                    "    <path d=\"{d}\" fill=\"none\" stroke=\"{core_color}\" stroke-width=\"{core_width:.2}\" stroke-opacity=\"{core_opacity:.2}\" stroke-linecap=\"round\" />\n"
                ));

                current = next;
            }
        }

        for i in 1..=max_num {
            let c = pos_to_coord(i);
            let (x, y) = if horizontal { (c, cross) } else { (cross, c) };
            if is_prime[i] {
                nodes_glow.push_str(&format!(
                    "    <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"9\" fill=\"#ffffff\" fill-opacity=\"0.45\" />\n"
                ));
                nodes_core.push_str(&format!(
                    "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"3.4\" fill=\"#ffffff\" />\n"
                ));
            } else {
                nodes_core.push_str(&format!(
                    "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2\" fill=\"#4a4a52\" fill-opacity=\"0.55\" />\n"
                ));
            }
        }
    };

    let (content_w, content_h) = match orientation {
        Orientation::Landscape => {
            let content_w = (max_num as f32 * spacing) + 2.0 * margin;
            let content_h = 2.0 * max_radius + 2.0 * pad;
            let mid = pad + max_radius;
            draw_sequence(&|i| margin + i as f32 * spacing, mid, true);
            (content_w, content_h)
        }
        Orientation::Portrait => {
            let content_h = (max_num as f32 * spacing) + 2.0 * margin;
            let content_w = 2.0 * max_radius + 2.0 * pad;
            let mid = pad + max_radius;
            draw_sequence(&|i| margin + i as f32 * spacing, mid, false);
            (content_w, content_h)
        }
        Orientation::Bloom => {
            let half_len = max_num as f32 * spacing;
            let gap = spacing;
            let content_h = 2.0 * half_len + gap + 2.0 * margin;
            let content_w = 2.0 * max_radius + 2.0 * pad;
            let mid = pad + max_radius;
            let center = content_h / 2.0;
            draw_sequence(&|i| center - gap / 2.0 - i as f32 * spacing, mid, false);
            draw_sequence(&|i| center + gap / 2.0 + i as f32 * spacing, mid, false);
            (content_w, content_h)
        }
    };

    let (canvas_w, canvas_h) = canvas_override.unwrap_or((content_w, content_h));
    let offset_x = (canvas_w - content_w) / 2.0;
    let offset_y = (canvas_h - content_h) / 2.0;

    let w = canvas_w.round() as i64;
    let h = canvas_h.round() as i64;

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">\n"
    );

    svg.push_str("  <defs>\n");
    svg.push_str("    <radialGradient id=\"bg\" cx=\"50%\" cy=\"40%\" r=\"75%\">\n");
    svg.push_str("      <stop offset=\"0%\" stop-color=\"#13141f\" />\n");
    svg.push_str("      <stop offset=\"100%\" stop-color=\"#020203\" />\n");
    svg.push_str("    </radialGradient>\n");
    svg.push_str("    <filter id=\"glow\" x=\"-60%\" y=\"-60%\" width=\"220%\" height=\"220%\">\n");
    svg.push_str("      <feGaussianBlur stdDeviation=\"4\" />\n");
    svg.push_str("    </filter>\n");
    svg.push_str("  </defs>\n");

    svg.push_str(&format!(
        "  <rect width=\"{w}\" height=\"{h}\" fill=\"url(#bg)\" />\n"
    ));

    svg.push_str(&format!(
        "  <g transform=\"translate({offset_x:.1} {offset_y:.1})\">\n"
    ));

    svg.push_str("    <g filter=\"url(#glow)\">\n");
    svg.push_str(&glow_layer);
    svg.push_str(&nodes_glow);
    svg.push_str("    </g>\n");

    svg.push_str("    <g>\n");
    svg.push_str(&core_layer);
    svg.push_str("    </g>\n");

    svg.push_str(&nodes_core);

    svg.push_str("  </g>\n");
    svg.push_str("</svg>");

    std::fs::create_dir_all("output")?;
    let mut file = File::create("output/sieve_wave.svg")?;
    file.write_all(svg.as_bytes())?;

    println!("Successfully generated sieve_wave.svg for N={max_num}!");

    Ok(())
}

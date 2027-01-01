use gpui::{Image, ImageFormat, SvgRenderer};
use homefolio::usb::Backdrop;
use std::sync::Arc;

// A saved picture, recognized by its leading bytes instead of its file name.
pub fn photo(bytes: Vec<u8>) -> Option<Arc<Image>> {
    let format = match bytes.as_slice() {
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [0xff, 0xd8, 0xff, ..] => ImageFormat::Jpeg,
        [b'G', b'I', b'F', b'8', ..] => ImageFormat::Gif,
        [b'B', b'M', ..] => ImageFormat::Bmp,
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => ImageFormat::Webp,
        _ => return None,
    };
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

// The phone's wallpaper preview, without what SpringBoard drew on it. The Home Screen
// preview has its icons and labels drawn in, so only its colours and light show. The Lock
// Screen preview stays sharp except its status bar, date, clock and home indicator.
// ponytail: decodes and blurs on the main thread at each load; cache the result if a large preview stalls the window.
pub fn backdrop(picture: &Image, kind: Backdrop, renderer: SvgRenderer) -> Option<Arc<Image>> {
    let data = picture.to_image_data(renderer).ok()?;
    let size = data.size(0);
    let (width, height) = (size.width.0 as usize, size.height.0 as usize);
    let pixels = data.as_bytes(0)?;
    let (pixels, width, height) = match kind {
        Backdrop::Lock => (hide_overlays(pixels, width, height)?, width, height),
        Backdrop::Home => soften(pixels, width, height)?,
    };
    Some(Arc::new(Image::from_bytes(
        ImageFormat::Bmp,
        bmp(&pixels, width, height),
    )))
}

// Blend the soft copy over the top band, fully to 26 % of the height then fading out by
// 34 %, and over the bottom 3 %, fading in over the 3 % above. Seen on one phone: the
// date and clock sit between 8 % and 22 %, the home indicator in the bottom 2 %.
pub fn hide_overlays(pixels: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    let (soft, soft_w, soft_h) = soften(pixels, width, height)?;
    let mut out = pixels[..width * height * 4].to_vec();
    for y in 0..height {
        let at = y as f32 / height as f32;
        let veil = ((0.34 - at) / 0.08).max((at - 0.94) / 0.03).clamp(0., 1.);
        if veil == 0. {
            continue;
        }
        let row = y * soft_h / height * soft_w;
        for x in 0..width {
            let from = (row + x * soft_w / width) * 4;
            for c in 0..4 {
                let i = (y * width + x) * 4 + c;
                let blend = f32::from(out[i]) * (1. - veil) + f32::from(soft[from + c]) * veil;
                out[i] = blend.round() as u8;
            }
        }
    }
    Some(out)
}

const SMALL: usize = 14;
const SCALE: usize = 24;

// Shrink 4-byte pixels to SMALL columns by averaging, blur that, then stretch it SCALE
// times with bilinear interpolation.
pub fn soften(pixels: &[u8], width: usize, height: usize) -> Option<(Vec<u8>, usize, usize)> {
    if width == 0 || height == 0 || pixels.len() < width * height * 4 {
        return None;
    }
    let (w, h) = (SMALL, (height * SMALL / width).clamp(1, 64));
    let mut small = vec![0f32; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (x0, x1) = (x * width / w, ((x + 1) * width / w).max(x * width / w + 1));
            let (y0, y1) = (
                y * height / h,
                ((y + 1) * height / h).max(y * height / h + 1),
            );
            let count = ((x1 - x0) * (y1 - y0)) as f32;
            for c in 0..4 {
                let sum: f32 = (y0..y1)
                    .flat_map(|sy| (x0..x1).map(move |sx| (sy * width + sx) * 4 + c))
                    .map(|i| f32::from(pixels[i]))
                    .sum();
                small[(y * w + x) * 4 + c] = sum / count;
            }
        }
    }
    let at = |image: &[f32], x: isize, y: isize, c: usize| {
        let (x, y) = (x.clamp(0, w as isize - 1), y.clamp(0, h as isize - 1));
        image[(y as usize * w + x as usize) * 4 + c]
    };
    // Two box passes, so rows of icons leave no bands.
    let blur = |image: &[f32]| -> Vec<f32> {
        (0..w * h * 4)
            .map(|i| {
                let (x, y, c) = ((i / 4 % w) as isize, (i / 4 / w) as isize, i % 4);
                let near = (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)));
                near.map(|(dx, dy)| at(image, x + dx, y + dy, c))
                    .sum::<f32>()
                    / 9.
            })
            .collect()
    };
    let blurred = blur(&blur(&small));
    let (big_w, big_h) = (w * SCALE, h * SCALE);
    let mut out = vec![0u8; big_w * big_h * 4];
    for y in 0..big_h {
        let fy = (y as f32 + 0.5) / SCALE as f32 - 0.5;
        let (y0, ty) = (fy.floor() as isize, fy - fy.floor());
        for x in 0..big_w {
            let fx = (x as f32 + 0.5) / SCALE as f32 - 0.5;
            let (x0, tx) = (fx.floor() as isize, fx - fx.floor());
            for c in 0..4 {
                let top = at(&blurred, x0, y0, c) * (1. - tx) + at(&blurred, x0 + 1, y0, c) * tx;
                let low =
                    at(&blurred, x0, y0 + 1, c) * (1. - tx) + at(&blurred, x0 + 1, y0 + 1, c) * tx;
                out[(y * big_w + x) * 4 + c] = (top * (1. - ty) + low * ty).round() as u8;
            }
        }
    }
    Some((out, big_w, big_h))
}

// An uncompressed 24-bit BMP of BGRA pixels, alpha dropped. GPUI decodes BMP without another crate.
pub fn bmp(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = (width * 3).div_ceil(4) * 4;
    let size = 54 + row * height;
    let mut out = Vec::with_capacity(size);
    let u32le = |n: usize| (n as u32).to_le_bytes();
    out.extend(b"BM");
    out.extend(u32le(size));
    out.extend([0; 4]);
    out.extend(u32le(54));
    out.extend(u32le(40));
    out.extend(u32le(width));
    out.extend(u32le(height));
    out.extend([1, 0, 24, 0]);
    out.extend([0; 24]);
    // Bottom row first.
    for y in (0..height).rev() {
        for x in 0..width {
            out.extend(&pixels[(y * width + x) * 4..][..3]);
        }
        out.resize(out.len() + row - width * 3, 0);
    }
    out
}

pub fn svg(source: &str) -> Arc<Image> {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        source.as_bytes().to_vec(),
    ))
}

// Original sample art. Each icon has the same intrinsic size as the S01 PNG samples.
#[cfg(any(debug_assertions, test))]
pub fn icon(name: &str) -> Arc<Image> {
    let (top, bottom, mark) = match name {
        "Maps" => (
            "bcf6cb",
            "48b89c",
            r##"<path fill="#3ba7fb" d="M0 64V41Q39 31 52 0h14v66z"/><path stroke="white" stroke-width="8" d="M-4 15 68 48M17 68 46 -3"/><circle fill="#235ddb" stroke="white" stroke-width="3" cx="32" cy="31" r="13"/><path d="m32 22 7 17-7-4-7 4z"/>"##,
        ),
        "Calls" => (
            "6de990",
            "05ad61",
            r##"<path d="M15 12q-8 7 4 24t27 16q6-1 7-8l-11-7-6 4q-9-5-13-14l4-6-6-10z"/>"##,
        ),
        "Camera" => (
            "f2f5fb",
            "b2b9cd",
            r##"<path fill="#172135" d="M11 22h10l4-6h14l4 6h10v26H11z"/><circle cx="32" cy="34" r="10" fill="#356394" stroke="white" stroke-width="3"/><circle cx="35" cy="31" r="3"/>"##,
        ),
        "Music" => (
            "ff789a",
            "eb1d4e",
            r##"<path d="M24 18 47 12v28a7 6 0 1 1-4-5V23l-15 4v18a7 6 0 1 1-4-5z"/>"##,
        ),
        "Journal" => (
            "eb9973",
            "ae503a",
            r##"<path d="M16 12h32v40H16z"/><path d="M22 12v40m5-30h15m-15 6h11" stroke="#b65c45" stroke-width="3"/>"##,
        ),
        "Weather" => (
            "359dfe",
            "8dcaff",
            r##"<circle cx="38" cy="24" r="12" fill="#ffda59"/><path d="M18 46a8 8 0 1 1 2-16 12 12 0 0 1 23 0 8 8 0 1 1 1 16z"/>"##,
        ),
        "Pulse" => (
            "ff7263",
            "dc2854",
            r##"<path d="M32 51 13 32C2 15 24 6 32 21 40 6 62 15 51 32Z"/><path fill="none" stroke="#ef4656" stroke-width="3" d="M11 32h14l4-7 6 13 4-6h14"/>"##,
        ),
        "Clock" => (
            "303a4b",
            "101724",
            r##"<circle cx="32" cy="32" r="24"/><path d="M32 15v17l11 6" fill="none" stroke="#121a25" stroke-linecap="round" stroke-width="4"/><path stroke="#ff563b" stroke-width="2" d="M28 37 47 16"/>"##,
        ),
        "Photos" => (
            "fff1da",
            "ffd49c",
            r##"<circle cx="37" cy="26" r="13" fill="#ff9957"/><path fill="#1eab92" d="M6 48 24 24l17 24z"/><path fill="#24759c" d="m24 48 17-17 17 17z"/>"##,
        ),
        "Podcasts" => (
            "d68bff",
            "7934dd",
            r##"<g fill="none" stroke="white" stroke-width="3"><circle cx="32" cy="29" r="20"/><circle cx="32" cy="29" r="13"/></g><circle cx="32" cy="28" r="6"/><path d="M25 42a7 7 0 0 1 14 0l-3 13h-8z"/>"##,
        ),
        "Timetable" => (
            "ff8250",
            "f04d32",
            r##"<rect x="12" y="15" width="40" height="35" rx="6"/><path stroke="#ef6037" stroke-width="4" d="M12 25h40M18 32h28m-28 9h15"/>"##,
        ),
        "Mail" => (
            "23c2ff",
            "0661ed",
            r##"<rect x="10" y="17" width="44" height="31" rx="5"/><path d="M10 19 32 36 54 19" fill="none" stroke="#1b9af7" stroke-width="3"/>"##,
        ),
        "Notes" => (
            "ffcd21",
            "ffad07",
            r##"<path d="M0 20h64v44H0z"/><path d="M13 29h38M13 37h38M13 45h28" stroke="#c5ccd0" stroke-width="3"/>"##,
        ),
        "Studio" => (
            "5753db",
            "252254",
            r##"<circle cx="25" cy="28" r="14" fill="#ff7a91"/><circle cx="39" cy="28" r="14" fill="#fcc86a" opacity=".85"/><circle cx="32" cy="40" r="14" fill="#59ecdf" opacity=".85"/>"##,
        ),
        "Compass" => (
            "314056",
            "121721",
            r##"<circle cx="32" cy="32" r="22" fill="none" stroke="#9cbbc4" stroke-width="2" stroke-dasharray="2 3"/><path d="M18 48 27 27 37 37Z"/><path fill="#ff533d" d="m27 27 19-11-9 21z"/>"##,
        ),
        "Books" => (
            "ffbc34",
            "fd7511",
            r##"<path d="M10 17q11-4 20 3v30q-9-7-20-4zm44 0q-11-4-20 3v30q9-7 20-4z"/>"##,
        ),
        "Files" => (
            "effbff",
            "bbdcff",
            r##"<path fill="#337be3" d="M10 16h16l6 6h22v24H10z"/><path fill="#50b9ff" d="M8 26h48l-4 23H12z"/>"##,
        ),
        "Messages" => (
            "49e6c6",
            "009986",
            r##"<path d="M32 13c-28 0-28 29-11 34l-4 7 14-5c31 0 30-36 1-36"/><path stroke="#16b69f" stroke-width="3" d="M20 27h24m-24 7h15"/>"##,
        ),
        "Focus" => (
            "797dfb",
            "513bba",
            r##"<path d="M36 10a22 22 0 1 0 17 30A23 23 0 0 1 36 10"/>"##,
        ),
        "Tickets" => (
            "ff9755",
            "dc4839",
            r##"<path d="M8 17h48v10a5 5 0 0 0 0 10v10H8V37a5 5 0 0 0 0-10z"/><path d="M39 17v30" stroke="#dc4839" stroke-width="3" stroke-dasharray="4"/>"##,
        ),
        "Stays" => (
            "488fdd",
            "2848b4",
            r##"<path d="M14 30 32 14l18 16v19H36V36h-8v13H14z"/>"##,
        ),
        _ => {
            let hash = name
                .bytes()
                .fold(0usize, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
            let (top, bottom) = [
                ("f76c6c", "a52c72"),
                ("8064ea", "253f87"),
                ("18c2bc", "04757c"),
                ("ffaa4b", "e25b3c"),
                ("298ef1", "3e42b5"),
                ("a1cc56", "15836b"),
            ][hash % 6];
            let mark = [
                r##"<path d="m8 48 18-33 10 18 7-11 13 26z"/>"##,
                r##"<circle cx="32" cy="32" r="18" stroke="white" fill="none" stroke-width="5"/><path d="M23 23 43 32 23 41Z"/>"##,
                r##"<path d="M15 14h15v16H15zm20 0h14v16H35zM15 35h15v15H15zm20 0h14v15H35z"/>"##,
                r##"<path d="m32 8 7 17 17 7-17 7-7 17-7-17-17-7 17-7z"/>"##,
                r##"<path d="M12 43V31q0-19 20-19t20 19v12h-9V31q0-10-11-10T21 31v12z"/><circle cx="32" cy="43" r="6"/>"##,
            ][hash / 6 % 5];
            (top, bottom, mark)
        }
    };
    svg(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="192" height="192" viewBox="0 0 64 64">
      <linearGradient id="g" x2="0" y2="1"><stop stop-color="#{top}"/><stop offset="1" stop-color="#{bottom}"/></linearGradient>
      <clipPath id="mask"><rect width="64" height="64" rx="15"/></clipPath>
      <g clip-path="url(#mask)" fill="white"><rect width="64" height="64" fill="url(#g)"/>{mark}</g>
    </svg>"##
    ))
}

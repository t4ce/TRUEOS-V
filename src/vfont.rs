//! CPU glyph coverage shared by document rendering and native window systems.
//!
//! Coverage comes from Microfont's line and quad geometry. Embedders remain
//! responsible for display-dependent sizing, caching, colour palettes and GPU
//! publication; this layer only turns a character and a pixel height into an
//! anti-aliased, colour-free coverage mask.

use alloc::vec;
use alloc::vec::Vec;

use microfont_upstream as microfont;

pub const MAX_EM_HEIGHT: u32 = 4096;

/// One colour-free anti-aliased glyph cell. A coverage of 255 is fully inked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlyphMask {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Whether the installed Microfont bundle has geometry for this scalar.
pub fn supports(character: char) -> bool {
    character == ' '
        || microfont::raster_line::glyph_strips(character).is_some()
        || microfont::raster_quad::glyph_quads(character).is_some()
}

/// Rasterize one scalar from Microfont's vector geometry.
///
/// `em_10mm_px` is the display's pixel size for ten millimetres and only tunes
/// the corner-quad budget. Geometry and advance remain anchored to the 6x11
/// source cell at every requested `height`.
pub fn rasterize(
    character: char,
    height: u32,
    em_10mm_px: Option<u32>,
) -> Result<GlyphMask, &'static str> {
    if height == 0 || height > MAX_EM_HEIGHT {
        return Err("font-glyph-size");
    }
    let width = (height * 6).div_ceil(11).max(1);
    let mut mask = GlyphMask {
        width,
        height,
        pixels: vec![0; width as usize * height as usize],
    };
    if character == ' ' {
        return Ok(mask);
    }
    let scale = height as f32 / 11.0;
    if let Some(strips) = microfont::raster_line::glyph_strips(character) {
        // This relative stroke weight keeps native round-ended geometry legible
        // at small sizes without accumulating bitmap stair steps.
        let radius = (scale * 0.40).max(0.375);
        for strip in strips {
            for segment in 0..strip.segments() {
                let a = strip.point(segment).unwrap();
                let b = strip.point(segment + 1).unwrap();
                raster_segment(
                    &mut mask,
                    [(a.x() as f32 + 0.5) * scale, (a.y() as f32 + 0.5) * scale],
                    [(b.x() as f32 + 0.5) * scale, (b.y() as f32 + 0.5) * scale],
                    radius,
                );
            }
        }
        return Ok(mask);
    }
    if let Some(quads) = microfont::raster_quad::glyph_quads_at_size(character, height, em_10mm_px)
    {
        for quad in quads {
            raster_quad(
                &mut mask,
                quad.vertices
                    .map(|point| [point[0] * scale, point[1] * scale]),
            );
        }
        return Ok(mask);
    }
    Err("font-missing-glyph")
}

/// Render a missing scalar as Microfont's question-mark fallback, then encode
/// the colour cell used by display and document producers.
pub fn grid_glyph(
    character: char,
    height: u32,
    em_10mm_px: Option<u32>,
) -> Result<Vec<u8>, &'static str> {
    let character = if supports(character) { character } else { '?' };
    let mask = rasterize(character, height, em_10mm_px)?;
    let mut pixels = Vec::with_capacity(8 + mask.pixels.len() * 4);
    pixels.extend_from_slice(&mask.width.to_le_bytes());
    pixels.extend_from_slice(&mask.height.to_le_bytes());
    for coverage in mask.pixels {
        let value = 255 - coverage;
        pixels.extend_from_slice(&[value, value, value, 255]);
    }
    Ok(pixels)
}

fn raster_segment(mask: &mut GlyphMask, a: [f32; 2], b: [f32; 2], radius: f32) {
    let left = libm::floorf(a[0].min(b[0]) - radius - 0.5).max(0.0) as u32;
    let top = libm::floorf(a[1].min(b[1]) - radius - 0.5).max(0.0) as u32;
    let right = libm::ceilf(a[0].max(b[0]) + radius + 0.5).min(mask.width as f32) as u32;
    let bottom = libm::ceilf(a[1].max(b[1]) + radius + 0.5).min(mask.height as f32) as u32;
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let length_squared = dx * dx + dy * dy;
    for y in top..bottom {
        for x in left..right {
            let px = x as f32 + 0.5 - a[0];
            let py = y as f32 + 0.5 - a[1];
            let t = if length_squared > 0.0 {
                ((px * dx + py * dy) / length_squared).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let distance =
                libm::sqrtf((px - t * dx) * (px - t * dx) + (py - t * dy) * (py - t * dy));
            let coverage = ((radius + 0.5 - distance).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            let at = y as usize * mask.width as usize + x as usize;
            mask.pixels[at] = mask.pixels[at].max(coverage);
        }
    }
}

fn raster_quad(mask: &mut GlyphMask, quad: [[f32; 2]; 4]) {
    let left =
        libm::floorf(quad.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min)).max(0.0) as u32;
    let top = libm::floorf(quad.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min)).max(0.0) as u32;
    let right = libm::ceilf(quad.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max))
        .min(mask.width as f32) as u32;
    let bottom = libm::ceilf(quad.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max))
        .min(mask.height as f32) as u32;
    // Four-by-four area samples preserve continuous diagonal ribbons and
    // fractional block edges without deriving any pixels from HEX masks.
    for y in top..bottom {
        for x in left..right {
            let mut count = 0u32;
            for sy in 0..4 {
                for sx in 0..4 {
                    let at = [
                        x as f32 + (sx as f32 + 0.5) * 0.25,
                        y as f32 + (sy as f32 + 0.5) * 0.25,
                    ];
                    let mut positive = false;
                    let mut negative = false;
                    for i in 0..4 {
                        let a = quad[i];
                        let b = quad[(i + 1) % 4];
                        let cross = (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0]);
                        positive |= cross > 0.0;
                        negative |= cross < 0.0;
                    }
                    count += u32::from(!(positive && negative));
                }
            }
            let coverage = ((count * 255 + 8) / 16) as u8;
            let at = y as usize * mask.width as usize + x as usize;
            mask.pixels[at] = mask.pixels[at].max(coverage);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_masks_have_coverage_and_missing_characters_are_absent() {
        let line = rasterize('A', 23, Some(46)).unwrap();
        assert!(line.pixels.iter().any(|&value| value == 255));
        assert!(line.pixels.iter().any(|&value| value > 0 && value < 255));
        assert!(
            rasterize(' ', 23, Some(46))
                .unwrap()
                .pixels
                .iter()
                .all(|&value| value == 0)
        );
        assert!(rasterize('\u{10ffff}', 23, Some(46)).is_err());
        assert!(!supports('\u{10ffff}'));
        assert!(supports('é'));
        assert!(supports('█'));
        assert!(
            rasterize('█', 22, Some(44))
                .unwrap()
                .pixels
                .iter()
                .all(|&value| value == 255)
        );
    }

    #[test]
    fn standalone_quad_symbols_render_without_missing_glyph_fallback() {
        for (character, top, bottom) in [('▬', 4, 7), ('■', 2, 7)] {
            assert!(supports(character));
            assert!(microfont::raster_line::glyph_strips(character).is_none());
            assert_eq!(
                microfont::raster_quad::glyph_quads(character)
                    .unwrap()
                    .len(),
                1
            );
            let mask = rasterize(character, 11, Some(22)).unwrap();
            assert_eq!((mask.width, mask.height), (6, 11));
            for (y, row) in mask.pixels.chunks_exact(6).enumerate() {
                let expected = if (top..bottom).contains(&y) { 255 } else { 0 };
                assert!(row.iter().all(|&coverage| coverage == expected));
            }
        }
    }

    #[test]
    fn rounded_box_corners_render_from_geometry() {
        for ch in ['╭', '╮', '╯', '╰'] {
            assert!(supports(ch));
            for height in [19, 38, 152] {
                let mask = rasterize(ch, height, Some(height * 2)).unwrap();
                assert!(mask.pixels.iter().any(|&coverage| coverage != 0));
            }
        }
    }

    #[test]
    fn grid_glyph_encodes_missing_scalars_with_question_mark() {
        let missing = grid_glyph('\u{10ffff}', 11, Some(22)).unwrap();
        let fallback = grid_glyph('?', 11, Some(22)).unwrap();
        assert_eq!(missing, fallback);
    }
}

// SPDX-FileCopyrightText: 2024 Shun Sakai
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use image::{
    ColorType, DynamicImage, ImageFormat, ImageResult, RgbaImage,
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::FilterType,
};

/// Creates favicons for Android.
pub fn for_android(image: &DynamicImage, filter: FilterType) -> Vec<DynamicImage> {
    let mut favicons = vec![DynamicImage::default(); 2];
    let sizes = [192, 512];
    for (i, size) in sizes.iter().enumerate() {
        favicons[i] = image.resize(*size, *size, filter);
    }
    favicons
}

/// Creates favicon for iOS.
pub fn for_apple(image: &DynamicImage, filter: FilterType) -> DynamicImage {
    let size = 180;
    image.resize(size, size, filter)
}

/// Creates PNG favicons.
pub fn png_favicons(image: &DynamicImage, filter: FilterType) -> Vec<DynamicImage> {
    let mut favicons = vec![DynamicImage::default(); 2];
    let sizes = [16, 32];
    for (i, size) in sizes.iter().enumerate() {
        favicons[i] = image.resize(*size, *size, filter);
    }
    favicons
}

/// Creates ICO favicon.
pub fn ico_favicon(image: &DynamicImage, filter: FilterType, is_png: bool) -> ImageResult<Vec<u8>> {
    let mut frames = Vec::with_capacity(3);
    let sizes = [16, 32, 48];
    for size in sizes {
        let favicon = image.resize(size, size, filter).into_rgba8();
        let buf = if is_png {
            let mut buf = Vec::new();
            favicon.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)?;
            buf
        } else {
            dib_frame(&favicon)
        };
        let frame = IcoFrame::with_encoded(buf, size, size, ColorType::Rgba8.into())?;
        frames.push(frame);
    }
    let mut buf = Vec::new();
    let encoder = IcoEncoder::new(&mut buf);
    encoder.encode_images(&frames)?;
    Ok(buf)
}

// ICO bitmap entries contain a DIB (no BMP file header), with double the
// height to account for the bottom-up BGRA pixels and 1-bit transparency mask.
fn dib_frame(image: &RgbaImage) -> Vec<u8> {
    let (width, height) = image.dimensions();
    let mut buf = Vec::new();
    buf.extend_from_slice(&40_u32.to_le_bytes()); // BITMAPINFOHEADER size
    buf.extend_from_slice(&width.to_le_bytes());
    buf.extend_from_slice(&(height * 2).to_le_bytes());
    buf.extend_from_slice(&1_u16.to_le_bytes());
    buf.extend_from_slice(&32_u16.to_le_bytes());
    buf.extend_from_slice(&[0; 24]); // BI_RGB, no color table

    for y in (0..height).rev() {
        for x in 0..width {
            let [r, g, b, a] = image.get_pixel(x, y).0;
            buf.extend_from_slice(&[b, g, r, a]);
        }
    }

    for y in (0..height).rev() {
        for byte in 0..width.div_ceil(32) * 4 {
            let mut mask = 0_u8;
            for bit in 0..8 {
                let x = byte * 8 + bit;
                if x < width && image.get_pixel(x, y).0[3] == 0 {
                    mask |= 0x80 >> bit;
                }
            }
            buf.push(mask);
        }
    }
    buf
}

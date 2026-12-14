//! Decoders for the page formats `image` can't open: AVIF, which it decodes
//! only through the system's dav1d, and JPEG XL, which it doesn't know.
//! Registered as `image`'s hooks, they open these files wherever a page's
//! format is guessed: import, the scene's sizes, the renderer, strips, the
//! colour profile and the gallery.

use std::io::Read as _;

use avif_decode::Image as Avif;
use bytemuck::Pod;
use image::{
    ColorType, ImageDecoder, ImageError, ImageResult,
    error::{DecodingError, ImageFormatHint},
    hooks::{GenericReader, register_decoding_hook, register_format_detection_hook},
};
use jxl_codec::{Channels, DecodeOptions, Decoder, Event, Pixels, SampleType};

/// Registers both formats with `image`. The process's hooks are added to on
/// every call, so it runs once, before anything decodes.
pub fn register() {
    // `????ftypavif`, the box's size masked out; the signature is checked
    // before `image`'s own, which can't decode without dav1d.
    register_format_detection_hook(
        "avif".into(),
        b"\0\0\0\0ftypavif",
        Some(&[0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]),
    );
    register_decoding_hook("avif".into(), Box::new(avif));
    // A bare codestream, and the container's signature box.
    register_format_detection_hook("jxl".into(), &[0xff, 0x0a], None);
    register_format_detection_hook(
        "jxl".into(),
        &[
            0, 0, 0, 0x0c, b'J', b'X', b'L', b' ', 0x0d, 0x0a, 0x87, 0x0a,
        ],
        None,
    );
    register_decoding_hook("jxl".into(), Box::new(jxl));
}

fn failed(format: &str, error: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> ImageError {
    ImageError::Decoding(DecodingError::new(
        ImageFormatHint::Name(format.to_owned()),
        error,
    ))
}

/// An AVIF, decoded whole when it's opened: avif-decode gives no size before
/// decoding. Its colour space isn't read, since avif-parse doesn't give the
/// `colr` box, so a page that isn't sRGB comes in unconverted.
fn avif(mut reader: GenericReader<'_>) -> ImageResult<Box<dyn ImageDecoder + '_>> {
    let mut data = Vec::new();
    reader.read_to_end(&mut data)?;
    let image = avif_decode::Decoder::from_avif(&data)
        .and_then(avif_decode::Decoder::to_image)
        .map_err(|error| failed("AVIF", error.to_string()))?;
    let (width, height) = match &image {
        Avif::Rgb8(i) => (i.width(), i.height()),
        Avif::Rgb16(i) => (i.width(), i.height()),
        Avif::Rgba8(i) => (i.width(), i.height()),
        Avif::Rgba16(i) => (i.width(), i.height()),
        Avif::Gray8(i) => (i.width(), i.height()),
        Avif::Gray16(i) => (i.width(), i.height()),
    };
    let (color, pixels) = match &image {
        Avif::Rgb8(i) => (ColorType::Rgb8, bytes(i.rows())),
        Avif::Rgb16(i) => (ColorType::Rgb16, bytes(i.rows())),
        Avif::Rgba8(i) => (ColorType::Rgba8, bytes(i.rows())),
        Avif::Rgba16(i) => (ColorType::Rgba16, bytes(i.rows())),
        Avif::Gray8(i) => (ColorType::L8, bytes(i.rows())),
        Avif::Gray16(i) => (ColorType::L16, bytes(i.rows())),
    };
    Ok(Box::new(AvifDecoder {
        width: width as u32,
        height: height as u32,
        color,
        pixels,
    }))
}

/// Rows of pixels as `image` lays them out: their samples' bytes in the
/// machine's order, with no padding.
fn bytes<'a, P: Pod>(rows: impl Iterator<Item = &'a [P]>) -> Vec<u8> {
    rows.flat_map(|row| bytemuck::cast_slice::<P, u8>(row).iter().copied())
        .collect()
}

struct AvifDecoder {
    width: u32,
    height: u32,
    color: ColorType,
    pixels: Vec<u8>,
}

impl ImageDecoder for AvifDecoder {
    fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn color_type(&self) -> ColorType {
        self.color
    }

    fn read_image(self, buf: &mut [u8]) -> ImageResult<()> {
        buf.copy_from_slice(&self.pixels);
        Ok(())
    }

    fn read_image_boxed(self: Box<Self>, buf: &mut [u8]) -> ImageResult<()> {
        (*self).read_image(buf)
    }
}

/// A JPEG XL, whose header and colour space are read when it's opened and
/// whose first frame is decoded only when its pixels are read, so asking
/// its size costs no decoding. It decodes as 8 bits, the depth every page
/// is drawn at, in its own colour space, whose ICC profile import converts
/// from.
fn jxl(mut reader: GenericReader<'_>) -> ImageResult<Box<dyn ImageDecoder + '_>> {
    let mut data = Vec::new();
    reader.read_to_end(&mut data)?;
    let fail = |error| failed("JPEG XL", error);
    let mut decoder = Decoder::new(&DecodeOptions {
        sample_type: Some(SampleType::U8),
        first_frame_only: true,
        ..DecodeOptions::default()
    })
    .map_err(fail)?;
    decoder.push(&data).map_err(fail)?;
    drop(data);
    decoder.finish();
    let mut info = None;
    let icc = loop {
        match decoder.next().map_err(fail)? {
            Event::Info(i) => info = Some(i),
            Event::Color(color) => break color.icc,
            // Boxes before the codestream.
            Event::Metadata(_) => {}
            _ => return Err(failed("JPEG XL", "the colour space comes before the image")),
        }
    };
    let info = info.ok_or_else(|| failed("JPEG XL", "the header comes before the colour space"))?;
    Ok(Box::new(JxlDecoder {
        decoder,
        width: info.width,
        height: info.height,
        color: match info.channels {
            Channels::Gray => ColorType::L8,
            Channels::GrayAlpha => ColorType::La8,
            Channels::Rgb => ColorType::Rgb8,
            Channels::Rgba => ColorType::Rgba8,
        },
        icc,
    }))
}

struct JxlDecoder {
    decoder: Decoder,
    width: u32,
    height: u32,
    color: ColorType,
    icc: Option<Vec<u8>>,
}

impl ImageDecoder for JxlDecoder {
    fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn color_type(&self) -> ColorType {
        self.color
    }

    fn icc_profile(&mut self) -> ImageResult<Option<Vec<u8>>> {
        Ok(self.icc.clone())
    }

    fn read_image(mut self, buf: &mut [u8]) -> ImageResult<()> {
        loop {
            match self.decoder.next() {
                Ok(Event::Frame(frame)) => {
                    let Pixels::U8(pixels) = frame.pixels else {
                        return Err(failed("JPEG XL", "the frame isn't 8-bit"));
                    };
                    buf.copy_from_slice(&pixels);
                    return Ok(());
                }
                Ok(Event::Done) => return Err(failed("JPEG XL", "the file has no frame")),
                Ok(_) => {}
                Err(error) => return Err(failed("JPEG XL", error)),
            }
        }
    }

    fn read_image_boxed(self: Box<Self>, buf: &mut [u8]) -> ImageResult<()> {
        (*self).read_image(buf)
    }
}

use std::env;
use std::io::Cursor;

use image::{AnimationDecoder, DynamicImage, ImageDecoder};
use image::codecs::gif::GifDecoder;
use image::codecs::png::PngDecoder;
use image::codecs::webp::WebPDecoder;

fn render_single_frame(_image: DynamicImage) -> anyhow::Result<()> {
    Ok(())
}

fn render_many_frames<'a>(_decoder: impl AnimationDecoder<'a> + ImageDecoder,
    ) -> anyhow::Result<()>
{
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let f = std::fs::read(&args[0])?;

    let cursor = Cursor::new(f);

    let reader = image::ImageReader::new(cursor);

    if args[1] == "png" {
        let decoder = PngDecoder::new(reader.into_inner())?;

        let apng = decoder.is_apng()?;

        if apng {
            let decoder = decoder.apng()?;

            render_many_frames(decoder)?;
        } else {
            let image = reader.decode()?;
            render_single_frame(image);
        }
    } else if args[1] == "gif" {
        let decoder = GifDecoder::new(reader.into_inner())?;

        render_many_frames(decoder)?;
    } else if args[1] == "webp" {
        let decoder = WebPDecoder::new(reader.into_inner())?;

        render_many_frames(decoder)?;
    }

    Ok(())
}

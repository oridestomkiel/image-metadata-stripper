use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

/// Strip EXIF and metadata from JPEG files
pub fn strip_jpeg_metadata(input_path: &Path, output_path: &Path) -> Result<()> {
    // Load the image
    let img = image::open(input_path)
        .context("Failed to open input image")?;

    // Create output file
    let output_file = File::create(output_path)
        .context("Failed to create output file")?;
    let writer = BufWriter::new(output_file);

    // Create JPEG encoder
    let mut encoder = JpegEncoder::new(writer);

    // Encode image (automatically strips metadata)
    encoder.encode(
        img.as_bytes(),
        img.width(),
        img.height(),
        img.color()
    ).context("Failed to encode JPEG image")?;

    Ok(())
}

/// Strip metadata from PNG files
pub fn strip_png_metadata(input_path: &Path, output_path: &Path) -> Result<()> {
    // For PNG, we need to manually strip metadata chunks
    let input_file = File::open(input_path)
        .context("Failed to open input PNG file")?;
    let mut reader = BufReader::new(input_file);

    let mut data = Vec::new();
    reader.read_to_end(&mut data)
        .context("Failed to read PNG file")?;

    // Strip PNG metadata chunks
    let cleaned_data = strip_png_chunks(&data)?;

    // Write cleaned data
    let output_file = File::create(output_path)
        .context("Failed to create output file")?;
    let mut writer = BufWriter::new(output_file);
    writer.write_all(&cleaned_data)
        .context("Failed to write cleaned PNG")?;
    writer.flush().context("Failed to flush writer")?;

    Ok(())
}

/// Remove metadata chunks from PNG data
fn strip_png_chunks(data: &[u8]) -> Result<Vec<u8>> {
    // PNG signature: 89 50 4E 47 0D 0A 1A 0A
    const PNG_SIGNATURE: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    if data.len() < 8 || &data[0..8] != PNG_SIGNATURE {
        anyhow::bail!("Invalid PNG signature");
    }

    let mut result = Vec::new();
    result.extend_from_slice(PNG_SIGNATURE);

    let mut pos = 8;

    // Critical chunks to keep: IHDR, PLTE, IDAT, IEND
    // Ancillary chunks to keep: tRNS (transparency)
    // Remove: tEXt, zTXt, iTXt, eXIf, tIME, pHYs, etc.
    let keep_chunks = ["IHDR", "PLTE", "IDAT", "IEND", "tRNS", "gAMA", "cHRM", "sRGB"];

    while pos < data.len() {
        if pos + 12 > data.len() {
            break;
        }

        // Read chunk length (4 bytes, big-endian)
        let length = u32::from_be_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ]) as usize;

        // Read chunk type (4 bytes)
        let chunk_type = std::str::from_utf8(&data[pos + 4..pos + 8])
            .unwrap_or("????");

        // Calculate total chunk size (length + type + data + CRC)
        let chunk_size = 12 + length;

        if pos + chunk_size > data.len() {
            break;
        }

        // Keep only allowed chunks
        if keep_chunks.contains(&chunk_type) {
            result.extend_from_slice(&data[pos..pos + chunk_size]);
        }

        pos += chunk_size;

        // Stop after IEND chunk
        if chunk_type == "IEND" {
            break;
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_png_signature() {
        const PNG_SIG: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
        assert_eq!(PNG_SIG.len(), 8);
    }

    #[test]
    fn test_invalid_png() {
        let invalid_data = vec![0x00, 0x01, 0x02, 0x03];
        assert!(strip_png_chunks(&invalid_data).is_err());
    }
}

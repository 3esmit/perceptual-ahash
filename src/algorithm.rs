//! ImageHash average_hash sets one bit per pixel above the 8×8 grayscale mean.

use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 8, 8);
    let sum: u32 = gray.iter().copied().map(u32::from).sum();
    vec![pack_hex(gray.into_iter().map(|p| 64 * u32::from(p) > sum))]
}

#[test]
fn packs_rows_msb_first_and_excludes_ties() {
    let mut pixels = [128; 8 * 8 * 3];
    pixels[..3].fill(1);
    pixels[30..33].fill(255); // Row 1, column 2. The mean stays at 128.
    let image = crate::Rgb {
        width: 8,
        height: 8,
        pixels: &pixels,
    };
    assert_eq!(hash(&image), ["0020000000000000"]);
}

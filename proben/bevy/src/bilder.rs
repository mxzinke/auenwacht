//! Pictures with all their smaller copies. The engine does not make them
//! for loose PNG files, and without them every roof would glitter.
use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType,
};
use bevy::prelude::*;
use std::path::Path;

pub fn laden(ordner: &Path, name: &str, farbe: bool) -> Image {
    let bytes = std::fs::read(ordner.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    let mut bild = Image::from_buffer(
        &bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        farbe,
        ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 4,
            ..default()
        }),
        RenderAssetUsages::RENDER_WORLD,
    )
    .unwrap_or_else(|e| panic!("{name}: {e}"));
    stufen(&mut bild, farbe);
    bild
}

fn stufen(bild: &mut Image, farbe: bool) {
    let (mut w, mut h) = (bild.width() as usize, bild.height() as usize);
    let zu: Vec<f32> = (0..256)
        .map(|i| {
            let x = i as f32 / 255.;
            if !farbe {
                x
            } else if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect();
    let von = |x: f32| {
        let y = if !farbe {
            x
        } else if x <= 0.0031308 {
            x * 12.92
        } else {
            1.055 * x.powf(1. / 2.4) - 0.055
        };
        (y * 255. + 0.5) as u8
    };
    let daten = bild.data.as_mut().unwrap();
    assert_eq!(daten.len(), w * h * 4, "nur RGBA mit acht Bit");
    let mut quelle = daten.clone();
    let mut zahl = 1;
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut ziel = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let mut summe = [0f32; 4];
                let mut gewicht = 0.;
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let o = ((2 * y + j).min(h - 1) * w + (2 * x + i).min(w - 1)) * 4;
                    let a = quelle[o + 3] as f32 / 255.;
                    // Colour under clear pixels must not bleed into the leaves.
                    let g = a + 0.001;
                    for k in 0..3 {
                        summe[k] += zu[quelle[o + k] as usize] * g;
                    }
                    summe[3] += a;
                    gewicht += g;
                }
                let o = (y * nw + x) * 4;
                for k in 0..3 {
                    ziel[o + k] = von(summe[k] / gewicht);
                }
                // Leaves would thin out with every step without a little more cover.
                ziel[o + 3] = (summe[3] / 4. * 255. * 1.06).min(255.) as u8;
            }
        }
        daten.extend_from_slice(&ziel);
        quelle = ziel;
        (w, h) = (nw, nh);
        zahl += 1;
    }
    bild.texture_descriptor.mip_level_count = zahl;
}

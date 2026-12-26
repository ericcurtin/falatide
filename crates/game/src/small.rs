// SPDX-License-Identifier: Apache-2.0
//! Phones get smaller files, made by the packaging: pressed models and light maps that the graphics card reads
//! compressed. This makes them models and pictures again.

use bevy::{
    asset::{
        AssetLoader, LoadContext, RenderAssetUsages,
        io::{
            AssetReader, AssetReaderError, AssetSource, AssetSourceBuilder, ErasedAssetReader, PathStream, Reader,
            VecReader,
        },
    },
    gltf::{Gltf, GltfLoaderSettings},
    image::{CompressedImageFormatSupport, CompressedImageFormats},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AstcBlock, AstcChannel, Extent3d, TextureDimension, TextureFormat},
};
use std::{io, path::Path, sync::LazyLock};

/// Whether the light maps are those for phones. A computer can show them too, to compare: the packaging leaves them in
/// `dist/phone-assets`, for `FALATIDE_ASSETS`.
pub fn maps() -> bool {
    static MAPS: LazyLock<bool> =
        LazyLock::new(|| Path::new(&crate::assets()).join("models/harbour-light.astc").is_file());
    cfg!(any(target_os = "android", target_os = "ios")) || *MAPS
}

/// Whether an asset is in the package.
pub fn there(path: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        let name = std::ffi::CString::new(path).unwrap_or_default();
        bevy::android::ANDROID_APP.get().is_some_and(|app| app.asset_manager().open(&name).is_some())
    }
    #[cfg(not(target_os = "android"))]
    Path::new(&crate::assets()).join(path).is_file()
}

/// Loads a model. Only the graphics card needs its shapes, above all those of the faces, so the other memory is given
/// back.
pub fn model(server: &AssetServer, path: String) -> Handle<Gltf> {
    let settings = |s: &mut GltfLoaderSettings| s.load_meshes = RenderAssetUsages::RENDER_WORLD;
    server.load_builder().with_settings(settings).load(path)
}

/// Reads the assets in `folder`.
pub fn source(folder: String) -> AssetSourceBuilder {
    let mut usual = AssetSource::get_default_reader(folder);
    AssetSourceBuilder::new(move || Box::new(Opener(usual())))
}

struct Opener(Box<dyn ErasedAssetReader>);

impl AssetReader for Opener {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let mut file = self.0.read(path).await?;
        if path.extension().is_none_or(|e| e != "glb") {
            return Ok(file);
        }
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).await?;
        let whole = falatide_press::open(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        Ok(Box::new(VecReader::new(whole)) as Box<dyn Reader>)
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        self.0.read_meta(path).await
    }

    async fn read_directory<'a>(&'a self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError> {
        self.0.read_directory(path).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.0.is_directory(path).await
    }
}

pub struct SmallPlugin;

impl Plugin for SmallPlugin {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        let known = app.world().get_resource::<CompressedImageFormatSupport>();
        let astc = known.is_some_and(|k| k.0.contains(CompressedImageFormats::ASTC_LDR));
        app.register_asset_loader(Astc { astc });
    }
}

/// Light maps as `astcenc` writes them.
#[derive(TypePath)]
struct Astc {
    /// The graphics card reads them itself.
    astc: bool,
}

impl AssetLoader for Astc {
    type Asset = Image;
    type Settings = ();
    type Error = BevyError;

    async fn load(&self, reader: &mut dyn Reader, _: &(), _: &mut LoadContext<'_>) -> Result<Image, BevyError> {
        let mut file = Vec::new();
        reader.read_to_end(&mut file).await?;
        Ok(image(file, self.astc).ok_or("a damaged light map")?)
    }

    fn extensions(&self) -> &[&str] {
        &["astc"]
    }
}

fn image(mut file: Vec<u8>, astc: bool) -> Option<Image> {
    let head: [u8; 16] = file.get(..16)?.try_into().ok()?;
    let side = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], 0]);
    let (w, h, block) = (side(7), side(10), head[4] as u32);
    let known = match block {
        4 => AstcBlock::B4x4,
        5 => AstcBlock::B5x5,
        6 => AstcBlock::B6x6,
        8 => AstcBlock::B8x8,
        _ => return None,
    };
    let blocks = (w.div_ceil(block) * h.div_ceil(block)) as usize;
    if head[..4] != [0x13, 0xAB, 0xA1, 0x5C] || head[5] as u32 != block || w * h == 0 || file.len() != 16 + blocks * 16
    {
        return None;
    }
    file.drain(..16);
    let (format, data) = if astc {
        (TextureFormat::Astc { block: known, channel: AstcChannel::Unorm }, file)
    } else {
        let mut points = vec![0u32; (w * h) as usize];
        let side = block as usize;
        texture2ddecoder::decode_astc(&file, w as usize, h as usize, side, side, &mut points).ok()?;
        // The decoder gives blue first.
        let turned = points.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]).collect();
        (TextureFormat::Rgba8Unorm, turned)
    };
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    // Only the graphics card needs them, so the other memory is given back.
    Some(Image::new(size, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_maps() {
        let mut file = vec![0x13, 0xAB, 0xA1, 0x5C, 5, 5, 1, 10, 0, 0, 5, 0, 0, 1, 0, 0];
        // Two blocks of a single colour: red, then a dark blue.
        for [r, g, b] in [[0xFFFFu16, 0, 0], [0, 0, 0x4040]] {
            file.extend([0xFC, 0xFD, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
            file.extend([r, g, b, 0xFFFF].iter().flat_map(|c| c.to_le_bytes()));
        }
        let soft = image(file.clone(), false).unwrap();
        let data = soft.data.unwrap();
        assert_eq!((soft.texture_descriptor.size.width, soft.texture_descriptor.size.height), (10, 5));
        assert_eq!((&data[..4], &data[36..40]), (&[255, 0, 0, 255][..], &[0, 0, 64, 255][..]));
        assert_eq!(image(file.clone(), true).unwrap().data.unwrap().len(), 32);
        file.pop();
        assert!(image(file, true).is_none() && image(Vec::new(), true).is_none());
    }
}

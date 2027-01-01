//! How sand, rock and the back of the tunnels are drawn: the grid goes to the
//! graphics card as a small picture of how solid each cell is, and the shader
//! (ground.wesl) finds the edge at every screen pixel.

use bevy::asset::{RenderAssetUsages, embedded_asset, embedded_path};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dPlugin};

use crate::sand::{Area, Grid, WORLD};

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "ground.wesl");
    app.add_plugins(Material2dPlugin::<GroundMaterial>::default());
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub struct GroundMaterial {
    #[uniform(0)]
    base: LinearRgba,
    #[uniform(0)]
    deep: LinearRgba,
    /// The line just inside the edge, as a tint.
    #[uniform(0)]
    edge: LinearRgba,
    #[texture(1)]
    #[sampler(2)]
    grid: Handle<Image>,
    #[uniform(0)]
    bone: LinearRgba,
    #[uniform(0)]
    bone_edge: LinearRgba,
    /// What's buried in it (fossils.rs).
    #[texture(3)]
    #[sampler(4)]
    fossils: Option<Handle<Image>>,
    #[uniform(0)]
    light: LinearRgba,
    #[uniform(0)]
    light_from: Vec4,
    /// The ground that light falls past.
    #[texture(5)]
    cover: Handle<Image>,
}

impl GroundMaterial {
    /// Ground that's `base` at the top and `deep` at the bottom. `edge`
    /// tints its outline, and `light` falls on it from above.
    pub fn new(grid: Handle<Image>, base: Color, deep: Color, edge: Color, light: Color) -> Self {
        Self {
            base: base.into(),
            deep: deep.into(),
            light: light.into(),
            light_from: Vec4::new(4.5, 0.1, 0.0, 0.0),
            cover: grid.clone(),
            edge: edge.into(),
            grid,
            bone: LinearRgba::NONE,
            bone_edge: LinearRgba::NONE,
            fossils: None,
        }
    }

    /// In the shadow of what's above it in another grid, its light's colour.
    pub fn under(self, cover: Handle<Image>) -> Self {
        Self {
            light_from: Vec4::new(15.0, 0.25, 1.0, 0.0),
            cover,
            ..self
        }
    }

    /// Plain all through, without specks or stones, as water is.
    pub fn plain(mut self) -> Self {
        self.light_from.w = 1.0;
        self
    }

    /// With bones in it. The more see-through their colours, the fainter.
    pub fn with_fossils(self, fossils: Handle<Image>, bone: Color, edge: Color) -> Self {
        Self {
            bone: bone.into(),
            bone_edge: edge.into(),
            fossils: Some(fossils),
            ..self
        }
    }
}

impl Material2d for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(
            bevy::asset::AssetPath::from_path_buf(embedded_path!("ground.wesl"))
                .with_source("embedded"),
        )
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

/// A grid as a picture, a byte to a cell, from the bottom row up.
pub fn grid_image(grid: &Grid) -> Image {
    let mut data = vec![0; (Grid::SIZE.x * Grid::SIZE.y) as usize];
    grid.write(&mut data, (Vec2::ZERO, WORLD));
    byte_image(Grid::SIZE, data)
}

/// A picture with a byte to a pixel.
pub fn byte_image(size: UVec2, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::R8Unorm,
        // Kept in main memory too, to change the sand as it's rubbed.
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

/// Bring part of a grid's picture up to date.
pub fn update_image(image: &mut Image, grid: &Grid, area: Area) {
    if let Some(data) = image.data.as_mut() {
        grid.write(data, area);
    }
}

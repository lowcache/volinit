//! Raster surfaces. Geometry (mesh projection, floor) is shared; each surface only strokes lines.
pub mod braille;
pub mod font;
pub mod kitty;

use crate::wire::mesh::Mesh;

/// Camera: rotation (yaw, pitch), centre and radius in surface units, perspective distance.
#[derive(Clone, Copy)]
pub struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub dist: f32,
}

pub trait Surface {
    fn size(&self) -> (f32, f32);
    fn line(&mut self, a: (f32, f32), b: (f32, f32), b0: f32, b1: f32);

    /// Projects and strokes every edge; the far side recedes hard.
    fn mesh(&mut self, m: &Mesh, v: View, gain: f32) {
        let proj: Vec<(f32, f32, f32)> = m
            .verts
            .iter()
            .map(|p| {
                let r = p.rot(v.yaw, v.pitch);
                let f = v.dist / (v.dist + r.z);
                let near = (1.0 - (r.z + 1.0) / 2.0).clamp(0.0, 1.0);
                let b = 0.07 + 0.93 * near.powf(1.8);
                (v.cx + r.x * v.radius * f, v.cy - r.y * v.radius * f, b * gain)
            })
            .collect();
        for &(a, b) in &m.edges {
            let (pa, pb) = (proj[a as usize], proj[b as usize]);
            self.line((pa.0, pa.1), (pb.0, pb.1), pa.2, pb.2);
        }
    }
}

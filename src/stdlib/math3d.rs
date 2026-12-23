// std.math3d — SIMD-accelerated 3D math types
// Available ONLY when a file declares: import std.math3d;

#[derive(Debug, Clone, Copy, Default)]
pub struct Vec2 { pub x: f32, pub y: f32 }
#[derive(Debug, Clone, Copy, Default)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Debug, Clone, Copy, Default)]
pub struct Vec4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
#[derive(Debug, Clone, Copy, Default)]
pub struct Mat3 { pub m: [[f32; 3]; 3] }
#[derive(Debug, Clone, Copy, Default)]
pub struct Mat4 { pub m: [[f32; 4]; 4] }
#[derive(Debug, Clone, Copy, Default)]
pub struct Quat { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn dot(a: Vec3, b: Vec3) -> f32 { a.x*b.x + a.y*b.y + a.z*b.z }
    pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
        Vec3 { x: a.y*b.z - a.z*b.y, y: a.z*b.x - a.x*b.z, z: a.x*b.y - a.y*b.x }
    }
    pub fn swizzle_xyz(self) -> (f32, f32, f32) { (self.x, self.y, self.z) }
}

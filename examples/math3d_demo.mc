import std.math3d;

fn main() -> i32 {
    a: vec3 = vec3(1.0, 0.0, 0.0);
    b: vec3 = vec3(0.0, 1.0, 0.0);
    c: vec3 = cross(a, b);
    "Cross product:\n";
    c.x; c.y; c.z;
    return 0;
}

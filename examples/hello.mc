import std.math3d;

extern "C" fn main() -> i32 {
    "Hello from MCC!\n";
    v: vec3 = vec3(1.0, 2.0, 3.0);
    dot: f32 = v.x * 2.0 + v.y * 3.0 + v.z * 4.0;
    if dot > 10.0 {
        "Dot is big\n";
    } else {
        "Dot is small\n";
    }
    return 0;
}

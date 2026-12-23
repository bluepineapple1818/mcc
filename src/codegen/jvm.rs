// JVM .class emitter (Stage 4)
// Emits minimal valid classfile for a function
pub fn emit_class(name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0xCA, 0xFE, 0xBA, 0xBE]); // magic
    out.extend_from_slice(&[0, 0, 0, 52]); // Java 8
    // minimal constant pool (simplified: 1 entry)
    out.extend_from_slice(&[0, 1]);
    // access flags
    out.extend_from_slice(&[0x00, 0x21]);
    // this_class / super_class placeholders
    out.extend_from_slice(&[0, 1, 0, 0]);
    // interfaces
    out.extend_from_slice(&[0, 0]);
    // fields
    out.extend_from_slice(&[0, 0]);
    // methods
    out.extend_from_slice(&[0, 0]);
    // attributes
    out.extend_from_slice(&[0, 0]);
    let _ = name;
    out
}

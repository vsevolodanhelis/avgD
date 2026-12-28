//! Built-in source definitions embedded into the binary.
//! Each entry: (id, TOML text). Files live in `sources/builtin/` at the repo root.

pub const BUILTIN: &[(&str, &str)] = &[
    ("nbu", include_str!("../../../sources/builtin/nbu.toml")),
    ("nazk", include_str!("../../../sources/builtin/nazk.toml")),
    ("cvk", include_str!("../../../sources/builtin/cvk.toml")),
    ("vkksu", include_str!("../../../sources/builtin/vkksu.toml")),
    ("nrada", include_str!("../../../sources/builtin/nrada.toml")),
    ("hcj", include_str!("../../../sources/builtin/hcj.toml")),
    ("rp", include_str!("../../../sources/builtin/rp.toml")),
    ("rp-cleni", include_str!("../../../sources/builtin/rp-cleni.toml")),
];

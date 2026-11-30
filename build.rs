// Incrusta en clipper.exe el icono y los datos de versión (nombre del producto, versión, copyright).
// Windows los muestra en Propiedades → Detalles, y SignPath exige que estén presentes para firmar.
// Si falta `windres` (MinGW), compila igual sin ellos y avisa; en CI se exige con CLIPPER_REQUIRE_RESOURCES=1.

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CLIPPER_REQUIRE_RESOURCES");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ico = out.join("clipper.ico");
    fs::write(&ico, make_ico(&[16, 24, 32, 48, 64, 256])).expect("escribir clipper.ico");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico.to_str().unwrap())
        .set("ProductName", "Clipper")
        .set("FileDescription", "Clipper - grabador de clips")
        .set("CompanyName", "Clipper (proyecto de código abierto)")
        .set("LegalCopyright", "© 2026 Juan García. Licencia MIT.")
        .set("OriginalFilename", "clipper.exe")
        .set("InternalName", "clipper");
    if let Err(e) = res.compile() {
        if env::var("CLIPPER_REQUIRE_RESOURCES").as_deref() == Ok("1") {
            panic!("no se pudieron incrustar el icono y la versión: {e}");
        }
        println!("cargo:warning=sin icono ni datos de versión en el exe (¿falta windres de MinGW en el PATH?): {e}");
    }
}

/// Icono .ico con varias resoluciones: el mismo círculo rojo de la bandeja, con bordes suavizados.
fn make_ico(sizes: &[u32]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes.iter().map(|&s| dib(s)).collect();
    let mut v = Vec::new();
    v.extend_from_slice(&[0, 0, 1, 0]);
    v.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (&s, img) in sizes.iter().zip(&images) {
        let b = if s >= 256 { 0 } else { s as u8 };
        v.extend_from_slice(&[b, b, 0, 0]);
        v.extend_from_slice(&1u16.to_le_bytes());
        v.extend_from_slice(&32u16.to_le_bytes());
        v.extend_from_slice(&(img.len() as u32).to_le_bytes());
        v.extend_from_slice(&offset.to_le_bytes());
        offset += img.len() as u32;
    }
    for img in images {
        v.extend_from_slice(&img);
    }
    v
}

/// Imagen BMP de 32 bits (BGRA, de abajo arriba) más la máscara AND, como la espera un .ico.
fn dib(s: u32) -> Vec<u8> {
    let mask_row = ((s + 31) / 32) * 4;
    let mut v = Vec::new();
    for x in [40u32, s, s * 2] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&32u16.to_le_bytes());
    for x in [0u32, s * s * 4 + mask_row * s, 0, 0, 0, 0] {
        v.extend_from_slice(&x.to_le_bytes());
    }
    let c = s as f32 / 2.0;
    let r = s as f32 * 14.0 / 32.0;
    for y in (0..s).rev() {
        for x in 0..s {
            // Cobertura del círculo con 4x4 submuestras por píxel.
            let mut hit = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let dx = x as f32 + (sx as f32 + 0.5) / 4.0 - c;
                    let dy = y as f32 + (sy as f32 + 0.5) / 4.0 - c;
                    if dx * dx + dy * dy <= r * r {
                        hit += 1;
                    }
                }
            }
            let a = (hit * 255 / 16) as u8;
            v.extend_from_slice(&[40, 40, 220, a]);
        }
    }
    v.extend(std::iter::repeat(0u8).take((mask_row * s) as usize));
    v
}

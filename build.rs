//! Embed the Tessera icon in Windows executables without requiring `rc.exe`.
//!
//! Windows can read an `.ico` only after it has been wrapped in the linker's
//! `.res` format. The build script writes a small RT_GROUP_ICON + RT_ICON
//! resource file in pure Rust, then hands it to `link.exe`.
//!
//! The same 64×64 RGBA data is passed to the windowing layer at runtime; this
//! resource only controls the file/Explorer icon shown outside the process.

use std::env;
use std::fs;
use std::path::PathBuf;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const LANG_EN_US: u16 = 0x0409;

fn main() {
    println!("cargo:rerun-if-changed=assets/brand/tessera.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }

    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico_path = root.join("assets/brand/tessera.ico");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let ico = fs::read(&ico_path).expect("read assets/brand/tessera.ico");
    let resource = build_resource(&ico);
    let res_path = out_dir.join("tessera-icon.res");
    fs::write(&res_path, resource).expect("write tessera-icon.res");

    // `link.exe` in recent MSVC toolchains rejects a raw `.res` file passed as
    // a link argument (LNK1136), even though the file is well-formed. Convert
    // it to a COFF object with the SDK's `cvtres`, which ships with MSVC and
    // needs no `rc.exe`.
    let obj_path = out_dir.join("tessera-icon.obj");
    let cvtres = find_cvtres();
    let status = std::process::Command::new(&cvtres)
        .arg("/nologo")
        .arg("/machine:x64")
        .arg(format!("/out:{}", obj_path.display()))
        .arg(&res_path)
        .status()
        .expect("run cvtres");
    assert!(
        status.success(),
        "cvtres failed to convert the icon resource"
    );
    println!("cargo:rustc-link-arg={}", obj_path.display());
}

fn build_resource(ico: &[u8]) -> Vec<u8> {
    assert!(ico.len() >= 6, "ICO header is truncated");
    assert_eq!(&ico[0..4], &[0, 0, 1, 0], "expected a one-image ICO header");
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    assert!(count > 0 && count <= 64, "unsupported ICO image count");
    assert!(ico.len() >= 6 + 16 * count, "ICO directory is truncated");

    let mut images = Vec::with_capacity(count);
    for i in 0..count {
        let entry = 6 + 16 * i;
        let width = ico[entry];
        let height = ico[entry + 1];
        let colors = ico[entry + 2];
        let planes = u16::from_le_bytes([ico[entry + 4], ico[entry + 5]]);
        let bit_count = u16::from_le_bytes([ico[entry + 6], ico[entry + 7]]);
        let bytes = u32::from_le_bytes([
            ico[entry + 8],
            ico[entry + 9],
            ico[entry + 10],
            ico[entry + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            ico[entry + 12],
            ico[entry + 13],
            ico[entry + 14],
            ico[entry + 15],
        ]) as usize;
        assert!(offset + bytes <= ico.len(), "ICO image is truncated");
        images.push(Image {
            width,
            height,
            colors,
            planes,
            bit_count,
            bytes: &ico[offset..offset + bytes],
        });
    }

    let mut group = Vec::with_capacity(6 + 14 * count);
    push_u16(&mut group, 0);
    push_u16(&mut group, 1);
    push_u16(&mut group, count as u16);
    for (i, image) in images.iter().enumerate() {
        group.push(image.width);
        group.push(image.height);
        group.push(image.colors);
        group.push(0);
        push_u16(&mut group, image.planes);
        push_u16(&mut group, image.bit_count);
        push_u32(&mut group, image.bytes.len() as u32);
        push_u16(&mut group, (i + 1) as u16);
    }

    let mut out = Vec::new();
    write_entry(&mut out, RT_GROUP_ICON, 1, &group);
    for (i, image) in images.iter().enumerate() {
        write_entry(&mut out, RT_ICON, (i + 1) as u16, image.bytes);
    }
    out
}

struct Image<'a> {
    width: u8,
    height: u8,
    colors: u8,
    planes: u16,
    bit_count: u16,
    bytes: &'a [u8],
}

fn write_entry(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    push_u32(out, data.len() as u32);
    push_u32(out, 32);
    push_u32(out, (u32::from(kind) << 16) | 0xffff);
    push_u32(out, (u32::from(name) << 16) | 0xffff);
    push_u32(out, 0);
    push_u16(out, 0x1030);
    push_u16(out, LANG_EN_US);
    push_u32(out, 0);
    push_u32(out, 0);
    out.extend_from_slice(data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn find_cvtres() -> PathBuf {
    if let Some(path) = find_on_path("cvtres.exe") {
        return path;
    }
    // CI does not initialize the MSVC shell. Ask vswhere for the VS install,
    // then look for cvtres under its MSVC toolset.
    let vswhere = env::var_os("ProgramFiles(x86)")
        .map(PathBuf::from)
        .map(|root| root.join("Microsoft Visual Studio/Installer/vswhere.exe"));
    if let Some(vswhere) = vswhere.filter(|path| path.is_file()) {
        let output = std::process::Command::new(vswhere)
            .args([
                "-latest",
                "-products",
                "*",
                "-requires",
                "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                "-property",
                "installationPath",
            ])
            .output()
            .expect("run vswhere");
        let install = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
        if let Ok(toolsets) = fs::read_dir(install.join("VC/Tools/MSVC")) {
            for toolset in toolsets.flatten() {
                let candidate = toolset.path().join("bin/Hostx64/x64/cvtres.exe");
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
    }
    panic!("cvtres.exe was not found; install the MSVC build tools");
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

fn push_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

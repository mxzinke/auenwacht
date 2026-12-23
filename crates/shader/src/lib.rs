//! The game writes its shaders in GLSL, the way three.js composes them. WebGPU
//! takes WGSL only. This crate resolves the preprocessor, throws away whatever
//! `main` never reaches, gathers all loose uniforms into one block with a
//! layout both sides agree on, splits textures from samplers and lets naga
//! write the WGSL. The browser gets the text and a description of what to bind.

mod rewrite;
mod tokens;

use naga::ShaderStage;
use naga::back::wgsl;
use naga::front::glsl;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use serde::Serialize;

/// One value in the block of uniforms, `at` in bytes.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Field {
    pub name: String,
    pub kind: String,
    /// 0 for a single value, else the length of the array.
    pub count: u32,
    pub at: u32,
}
/// `slot` is the binding of the texture; its sampler follows right after.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub kind: String,
    pub slot: u32,
    /// Bit 1 seen by the vertices, bit 2 by the fragments.
    pub stages: u8,
}
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub kind: String,
    pub slot: u32,
}
#[derive(Serialize, Debug, Default)]
pub struct Program {
    pub vertex: String,
    pub fragment: String,
    /// Values that belong to the material, and to the pass it is drawn in.
    pub fields: Vec<Field>,
    pub size: u32,
    /// Values that belong to the single object.
    pub object: Vec<Field>,
    pub object_size: u32,
    pub sheets: Vec<Sheet>,
    pub inputs: Vec<Input>,
    /// Number of colours the fragments write.
    pub colours: u32,
}

fn compile(text: &str, stage: ShaderStage) -> Result<String, String> {
    let mut front = glsl::Frontend::default();
    let mut module = front
        .parse(&glsl::Options::from(stage), text)
        .map_err(|e| format!("{}\n{}", e.emit_to_string(text), text))?;
    naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
    // Whether a texture is only read where all pixels agree cannot be proved
    // for these shaders, and the browser is told so below.
    let info = Validator::new(
        ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY,
        Capabilities::all(),
    )
    .validate(&module)
    .map_err(|e| format!("{}\n{}", e.emit_to_string(text), text))?;
    let body = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty())
        .map_err(|e| e.to_string())?;
    Ok(format!("diagnostic(off, derivative_uniformity);\n{body}"))
}

/// Both stages of one program.
pub fn translate(vertex: &str, fragment: &str) -> Result<Program, String> {
    let rewrite::Pair {
        vertex,
        fragment,
        mut program,
    } = rewrite::pair(vertex, fragment)?;
    program.vertex = compile(&vertex, ShaderStage::Vertex)?;
    program.fragment = compile(&fragment, ShaderStage::Fragment)?;
    Ok(program)
}

/// Text goes in and out through two plain functions, so the browser needs no
/// generated glue for this one.
#[cfg(target_arch = "wasm32")]
mod door {
    #[unsafe(no_mangle)]
    pub extern "C" fn room(len: usize) -> *mut u8 {
        let mut space = Vec::<u8>::with_capacity(len);
        let at = space.as_mut_ptr();
        std::mem::forget(space);
        at
    }
    /// `at` holds the vertex text, then the fragment text. The answer starts
    /// with its length and a flag for failure, four bytes each.
    ///
    /// # Safety
    /// `at` comes from `room` with at least `vertex + fragment` bytes.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn translate(at: *mut u8, vertex: usize, fragment: usize) -> *const u8 {
        let all = unsafe { Vec::from_raw_parts(at, vertex + fragment, vertex + fragment) };
        let text = String::from_utf8_lossy(&all);
        let (v, f) = text.split_at(vertex);
        let (bad, body) = match super::translate(v, f) {
            Ok(p) => (0u32, serde_json::to_string(&p).unwrap_or_default()),
            Err(e) => (1u32, e),
        };
        let mut out = Vec::with_capacity(body.len() + 8);
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&bad.to_le_bytes());
        out.extend_from_slice(body.as_bytes());
        Box::leak(out.into_boxed_slice()).as_ptr()
    }
    /// # Safety
    /// `at` was returned by `translate` and `len` is the length it carried.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn done(at: *mut u8, len: usize) {
        drop(unsafe { Vec::from_raw_parts(at, len + 8, len + 8) });
    }
}

//! From the GLSL of WebGL to the GLSL of Vulkan, which naga understands.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::tokens::{Words, join, split};
use crate::{Field, Input, Program, Sheet};

pub struct Pair {
    pub vertex: String,
    pub fragment: String,
    pub program: Program,
}

/// Values that change with every single object.
const OBJECT: [&str; 4] = [
    "modelMatrix",
    "modelViewMatrix",
    "normalMatrix",
    "receiveShadow",
];
const READS: [&str; 9] = [
    "texture",
    "textureLod",
    "textureGrad",
    "textureOffset",
    "texelFetch",
    "textureSize",
    "texture2D",
    "texture2DLodEXT",
    "texture2DGradEXT",
];

#[derive(Clone, Debug)]
struct Variable {
    name: String,
    kind: String,
    /// None for a single value.
    count: Option<u32>,
    flat: bool,
}
/// Something at the outermost level: a function, a struct, a constant.
struct Piece {
    names: Vec<String>,
    words: Words,
    /// Sampler parameters of a function.
    function: bool,
}
#[derive(Default)]
struct Stage {
    pieces: Vec<Piece>,
    uniforms: Vec<Variable>,
    inputs: Vec<Variable>,
    outputs: Vec<Variable>,
    invariant: bool,
}

fn sampler(kind: &str) -> bool {
    kind.contains("sampler")
}
fn is_name(w: &str) -> bool {
    w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
}

fn parse(text: &str, vertex: bool) -> Result<Stage, String> {
    let words: Words = split(text)?
        .into_iter()
        .filter(|w| !matches!(w.as_str(), "highp" | "mediump" | "lowp"))
        .collect::<Words>();
    // `const in` says the same as `in`.
    let words: Words = (0..words.len())
        .filter(|&i| words[i] != "const" || words.get(i + 1).is_none_or(|n| n != "in"))
        .map(|i| words[i].clone())
        .collect();
    let mut stage = Stage::default();
    let mut i = 0;
    while i < words.len() {
        // One declaration ends at a semicolon outside of braces, or at the
        // closing brace of a function.
        let start = i;
        let (mut depth, mut brace, mut round) = (0i32, None, None);
        while i < words.len() {
            match words[i].as_str() {
                "{" => {
                    brace.get_or_insert(i);
                    depth += 1;
                }
                "}" => {
                    depth -= 1;
                    let function = brace > Some(start) && words[brace.unwrap_or(1) - 1] == ")";
                    if depth == 0 && function {
                        break;
                    }
                }
                "(" if depth == 0 => {
                    round.get_or_insert(i);
                }
                ";" if depth == 0 => break,
                _ => {}
            }
            i += 1;
        }
        let end = (i + 1).min(words.len());
        i = end;
        let mut part = &words[start..end];
        if part.is_empty() || part == [";"] || part[0] == "precision" {
            continue;
        }
        if part[0] == "invariant" {
            stage.invariant = true;
            continue;
        }
        if part[0] == "layout" {
            let close = part.iter().position(|w| w == ")").unwrap_or(0);
            part = &part[close + 1..];
        }
        let flat = part[0] == "flat";
        if flat {
            part = &part[1..];
        }
        let list = match (part[0].as_str(), vertex) {
            ("uniform", _) => Some(&mut stage.uniforms),
            ("attribute", _) | ("in", _) => Some(&mut stage.inputs),
            ("varying", true) | ("out", _) => Some(&mut stage.outputs),
            ("varying", false) => Some(&mut stage.inputs),
            _ => None,
        };
        if let Some(list) = list {
            let kind = part[1].clone();
            let mut at = 2;
            while at < part.len() {
                let name = part[at].clone();
                let mut count = None;
                if part.get(at + 1).is_some_and(|w| w == "[") {
                    let close = at + part[at..].iter().position(|w| w == "]").unwrap_or(2);
                    count = Some(sum(&part[at + 2..close])?);
                    at = close;
                }
                list.push(Variable {
                    name,
                    kind: kind.clone(),
                    count,
                    flat,
                });
                at += 2;
            }
            continue;
        }
        let function = part.last().is_some_and(|w| w == "}");
        let names = if part[0] == "struct" {
            vec![part[1].clone()]
        } else if function || (round.is_some() && !part.iter().any(|w| w == "=")) {
            let open = part.iter().position(|w| w == "(").unwrap_or(1);
            vec![part[open - 1].clone()]
        } else {
            globals(part)
        };
        stage.pieces.push(Piece {
            names,
            words: part.to_vec(),
            function: function && part[0] != "struct",
        });
    }
    Ok(stage)
}

/// Array lengths are plain numbers or tiny sums after the preprocessor.
fn sum(words: &[String]) -> Result<u32, String> {
    let (mut total, mut sign) = (0i64, 1);
    for w in words {
        match w.as_str() {
            "+" => sign = 1,
            "-" => sign = -1,
            "(" | ")" => {}
            n => {
                total += sign
                    * n.parse::<i64>()
                        .map_err(|_| format!("Array length {words:?}"))?
            }
        }
    }
    Ok(total.max(0) as u32)
}

/// Names declared by `const float a=1.,b=2.;` and the like.
fn globals(part: &[String]) -> Vec<String> {
    let mut names = vec![];
    let mut depth = 0;
    let mut expect = false;
    let first = part.iter().position(|w| w != "const").unwrap_or(0) + 1;
    for (i, w) in part.iter().enumerate().skip(first) {
        match w.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => depth -= 1,
            "," if depth == 0 => expect = true,
            _ if depth == 0 && is_name(w) && (expect || i == first || part[i - 1] == "]") => {
                names.push(w.clone());
                expect = false;
            }
            _ => {}
        }
    }
    names
}

/// Drop every piece that main does not reach, directly or by another piece.
fn prune(stage: &mut Stage) -> HashSet<String> {
    let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, p) in stage.pieces.iter().enumerate() {
        for n in &p.names {
            by_name.entry(n).or_default().push(i);
        }
    }
    let mut keep = BTreeSet::new();
    let mut used = HashSet::new();
    let mut open: Vec<usize> = by_name.get("main").cloned().unwrap_or_default();
    // Structs of uniforms are only named by their declaration.
    let kinds: Vec<_> = stage.uniforms.iter().map(|u| u.kind.as_str()).collect();
    for k in kinds {
        open.extend(by_name.get(k).into_iter().flatten());
    }
    while let Some(i) = open.pop() {
        if !keep.insert(i) {
            continue;
        }
        let words = &stage.pieces[i].words;
        for (k, w) in words.iter().enumerate() {
            if !is_name(w) || (k > 0 && words[k - 1] == ".") {
                continue;
            }
            if used.insert(w.clone()) {
                open.extend(by_name.get(w.as_str()).into_iter().flatten());
            }
        }
    }
    let mut i = 0;
    stage.pieces.retain(|_| {
        i += 1;
        keep.contains(&(i - 1))
    });
    used
}

/// Alignment, size and stride in an array, as std140 and WGSL both see them.
fn measure(kind: &str) -> Option<(u32, u32)> {
    Some(match kind {
        "float" | "int" | "uint" | "bool" => (4, 4),
        "vec2" | "ivec2" | "uvec2" => (8, 8),
        "vec3" | "ivec3" => (16, 12),
        "vec4" | "ivec4" | "uvec4" => (16, 16),
        "mat3" => (16, 48),
        "mat4" => (16, 64),
        _ => return None,
    })
}
/// Order by alignment and fill the gap behind every vec3, so that nobody has
/// to agree on padding rules.
fn arrange(
    list: Vec<Variable>,
    structs: &HashMap<String, u32>,
) -> Result<(Vec<Field>, u32), String> {
    let mut big = vec![];
    let mut threes = vec![];
    let mut twos = vec![];
    let mut ones = vec![];
    for v in list {
        let Some((align, size)) = measure(&v.kind) else {
            let size = *structs
                .get(&v.kind)
                .ok_or(format!("Uniform of kind {}", v.kind))?;
            big.push((v, size));
            continue;
        };
        if v.count.is_some() && size < 12 {
            return Err(format!("Array {} needs elements of a vec4", v.name));
        }
        match (align, size) {
            (16, 12) if v.count.is_none() => threes.push(v),
            (16, _) => big.push((v, size.next_multiple_of(16))),
            (8, _) => twos.push(v),
            _ => ones.push(v),
        }
    }
    let mut at = 0;
    let mut out = vec![];
    let mut put = |v: Variable, size: u32, at: &mut u32| {
        out.push(Field {
            name: v.name,
            kind: v.kind,
            count: v.count.unwrap_or(0),
            at: *at,
        });
        *at += size * v.count.unwrap_or(1);
    };
    for (v, size) in big {
        put(v, size, &mut at);
    }
    let mut hole = 0;
    for v in threes {
        put(v, 12, &mut at);
        let filler = ones.pop().unwrap_or_else(|| {
            hole += 1;
            Variable {
                name: format!("hole{hole}"),
                kind: "float".into(),
                count: None,
                flat: false,
            }
        });
        put(filler, 4, &mut at);
    }
    for v in twos {
        put(v, 8, &mut at);
    }
    for v in ones {
        put(v, 4, &mut at);
    }
    Ok((out, at.next_multiple_of(16)))
}

/// Fill a struct up to whole vec4s, as arrays of them demand, and say how
/// large it is. None for structs with members no block takes.
fn pad(words: &mut Words) -> Option<u32> {
    let open = words.iter().position(|w| w == "{")?;
    let mut at = 0u32;
    for i in open + 1..words.len() {
        if matches!(words[i - 1].as_str(), "{" | ";") && words[i] != "}" {
            let (align, size) = measure(&words[i])?;
            at = at.next_multiple_of(align) + size;
        }
    }
    let close = words.iter().rposition(|w| w == "}")?;
    let fill = (at.next_multiple_of(16) - at) / 4;
    for i in (0..fill).rev() {
        let one = ["float".into(), format!("hole{i}"), ";".into()];
        words.splice(close..close, one);
    }
    Some(at.next_multiple_of(16))
}

fn block(name: &str, binding: u32, fields: &[Field]) -> String {
    let mut out = format!("layout(std140,set=0,binding={binding}) uniform {name} {{\n");
    for f in fields {
        let kind = if f.kind == "bool" { "int" } else { &f.kind };
        out += &format!("{kind} {}", f.name);
        if f.count > 0 {
            out += &format!("[{}]", f.count);
        }
        out += ";\n";
    }
    out + "};\n"
}

/// `texture(map,uv)` becomes `texture(sampler2D(map,map_s),uv)`; handing a
/// sampler on to a function hands on both halves.
fn halves(
    words: &[String],
    known: &HashMap<String, (String, bool)>,
    bools: &HashSet<String>,
    single: &HashSet<String>,
) -> Words {
    let mut local = known.clone();
    let mut out = Words::with_capacity(words.len() + 32);
    let mut i = 0;
    while i < words.len() {
        let w = &words[i];
        if sampler(w) && words.get(i + 1).is_some_and(|n| is_name(n)) {
            // A parameter.
            let name = &words[i + 1];
            local.insert(name.clone(), (w.clone(), false));
            out.push(w.replace("sampler", "texture").replace("Shadow", ""));
            out.push(name.clone());
            out.push(",".into());
            out.push(
                if w.ends_with("Shadow") {
                    "samplerShadow"
                } else {
                    "sampler"
                }
                .into(),
            );
            out.push(format!("{name}_s"));
            i += 2;
            continue;
        }
        let member = i > 0 && words[i - 1] == ".";
        if !member && let Some((kind, array)) = local.get(w) {
            let read = i > 1 && words[i - 1] == "(" && READS.contains(&words[i - 2].as_str());
            if read {
                out.extend([
                    kind.clone(),
                    "(".into(),
                    w.clone(),
                    ",".into(),
                    format!("{w}_s"),
                    ")".into(),
                ]);
            } else {
                out.extend([w.clone(), ",".into(), format!("{w}_s")]);
            }
            i += if *array { 4 } else { 1 };
            continue;
        }
        if !member && single.contains(w) {
            out.push(w.clone());
            i += 4;
            continue;
        }
        if !member && bools.contains(w) {
            out.push(format!("({w}!=0)"));
        } else if READS[6..].contains(&w.as_str()) {
            out.push(
                match w.as_str() {
                    "texture2D" => "texture",
                    "texture2DLodEXT" => "textureLod",
                    _ => "textureGrad",
                }
                .into(),
            );
        } else {
            out.push(w.clone());
        }
        i += 1;
    }
    out
}

/// Vertices have no neighbours to pick a level of detail from.
fn finest(words: &Words) -> Words {
    let mut out = Words::with_capacity(words.len());
    let mut open: Vec<i32> = vec![];
    let mut depth = 0;
    for (i, w) in words.iter().enumerate() {
        let read = matches!(w.as_str(), "texture" | "texture2D")
            && words.get(i + 1).is_some_and(|n| n == "(");
        match w.as_str() {
            "(" => depth += 1,
            ")" => {
                if open.last() == Some(&depth) {
                    open.pop();
                    out.extend([",".into(), "0.".into()]);
                }
                depth -= 1;
            }
            _ => {}
        }
        if read {
            open.push(depth + 1);
            out.push("textureLod".into());
        } else {
            out.push(w.clone());
        }
    }
    out
}

pub fn pair(vertex: &str, fragment: &str) -> Result<Pair, String> {
    let mut v = parse(vertex, true).map_err(|e| format!("vertex: {e}"))?;
    let mut f = parse(fragment, false).map_err(|e| format!("fragment: {e}"))?;
    let (uv, uf) = (prune(&mut v), prune(&mut f));
    v.uniforms
        .retain(|u| uv.contains(&u.name) && u.count != Some(0));
    f.uniforms
        .retain(|u| uf.contains(&u.name) && u.count != Some(0));
    f.inputs.retain(|u| uf.contains(&u.name));
    v.inputs.retain(|u| uv.contains(&u.name));

    // Structs may be declared by one stage only, but the block names them.
    let mut structs = BTreeMap::new();
    for p in v.pieces.iter().chain(&f.pieces) {
        if p.words[0] == "struct" {
            structs
                .entry(p.words[1].clone())
                .or_insert_with(|| p.words.clone());
        }
    }
    let mut sizes = HashMap::new();
    for (name, words) in &mut structs {
        if let Some(size) = pad(words) {
            sizes.insert(name.clone(), size);
        }
    }

    let mut program = Program::default();
    let mut all: BTreeMap<String, Variable> = BTreeMap::new();
    let mut stages: BTreeMap<String, u8> = BTreeMap::new();
    for (list, bit) in [(&v.uniforms, 1u8), (&f.uniforms, 2)] {
        for u in list {
            *stages.entry(u.name.clone()).or_default() |= bit;
            all.insert(u.name.clone(), u.clone());
        }
    }
    let (sheets, loose): (Vec<_>, Vec<_>) = all.into_values().partition(|u| sampler(&u.kind));
    let (object, paint): (Vec<_>, Vec<_>) = loose
        .into_iter()
        .partition(|u| OBJECT.contains(&u.name.as_str()));
    (program.fields, program.size) = arrange(paint, &sizes)?;
    (program.object, program.object_size) = arrange(object, &sizes)?;
    for (i, s) in sheets.iter().enumerate() {
        if s.count.is_some_and(|n| n > 1) {
            return Err(format!("More than one texture in {}", s.name));
        }
        program.sheets.push(Sheet {
            name: s.name.clone(),
            kind: s.kind.clone(),
            slot: 2 + 2 * i as u32,
            stages: stages[&s.name],
        });
    }
    let known: HashMap<_, _> = sheets
        .iter()
        .map(|s| (s.name.clone(), (s.kind.clone(), s.count.is_some())))
        .collect();
    let bools: HashSet<_> = (program.fields.iter().chain(&program.object))
        .filter(|f| f.kind == "bool")
        .map(|f| f.name.clone())
        .collect();

    // Arrays of one lose their index: no varying may be an array.
    let single: HashSet<_> = (v.outputs.iter().chain(&f.inputs))
        .filter(|o| o.count == Some(1))
        .map(|o| o.name.clone())
        .collect();
    let mut texts = vec![];
    for (stage, used, bit) in [(&v, &uv, 1u8), (&f, &uf, 2)] {
        let mut out = String::from("#version 450\n");
        if bit == 1 {
            out += "layout(constant_id=0) const float UPSIDE=-1.;\n";
        }
        for name in structs.keys() {
            if program.fields.iter().any(|f| &f.kind == name) {
                out += &join(&structs[name]);
            }
        }
        // A stage that needs none of a block does not mention it.
        let needs = |list: &[Field]| list.iter().any(|f| used.contains(&f.name));
        if needs(&program.fields) {
            out += &block("Paint", 0, &program.fields);
        }
        if needs(&program.object) {
            out += &block("Object", 1, &program.object);
        }
        for s in program.sheets.iter().filter(|s| s.stages & bit > 0) {
            let shadow = s.kind.ends_with("Shadow");
            out += &format!(
                "layout(set=0,binding={}) uniform {} {};\nlayout(set=0,binding={}) uniform {} {}_s;\n",
                s.slot,
                s.kind.replace("sampler", "texture").replace("Shadow", ""),
                s.name,
                s.slot + 1,
                if shadow { "samplerShadow" } else { "sampler" },
                s.name,
            );
        }
        let mut setup = String::new();
        if bit == 1 {
            let mut slot = 0;
            for a in &stage.inputs {
                if a.kind == "mat4" {
                    out += &format!("mat4 {};\n", a.name);
                    for c in 0..4 {
                        out += &format!("layout(location={slot}) in vec4 {}_{c};\n", a.name);
                        program.inputs.push(Input {
                            name: format!("{}_{c}", a.name),
                            kind: "vec4".into(),
                            slot,
                        });
                        slot += 1;
                    }
                    let n = &a.name;
                    setup += &format!("{n}=mat4({n}_0,{n}_1,{n}_2,{n}_3);\n");
                } else {
                    out += &format!("layout(location={slot}) in {} {};\n", a.kind, a.name);
                    program.inputs.push(Input {
                        name: a.name.clone(),
                        kind: a.kind.clone(),
                        slot,
                    });
                    slot += 1;
                }
            }
            for o in &stage.outputs {
                // What the fragments never read stays a private note.
                match f.inputs.iter().position(|i| i.name == o.name) {
                    Some(slot) => {
                        out += &format!(
                            "layout(location={slot}) {}out {} {};\n",
                            if o.flat { "flat " } else { "" },
                            o.kind,
                            o.name
                        )
                    }
                    None => out += &format!("{} {};\n", o.kind, o.name),
                }
            }
            if stage.invariant {
                out += "invariant gl_Position;\n";
            }
        } else {
            for (slot, i) in stage.inputs.iter().enumerate() {
                if !v.outputs.iter().any(|o| o.name == i.name) {
                    return Err(format!("Nobody writes {}", i.name));
                }
                out += &format!(
                    "layout(location={slot}) {}in {} {};\n",
                    if i.flat { "flat " } else { "" },
                    i.kind,
                    i.name
                );
            }
            let mut outs = stage.outputs.clone();
            if outs.is_empty() && used.contains("gl_FragColor") {
                outs.push(Variable {
                    name: "gl_FragColor".into(),
                    kind: "vec4".into(),
                    count: None,
                    flat: false,
                });
            }
            program.colours = outs.len() as u32;
            for (slot, o) in outs.iter().enumerate() {
                out += &format!(
                    "layout(location={slot}) out {} {};\n",
                    o.kind,
                    o.name.replace("gl_FragColor", "fragColour")
                );
            }
        }
        if used.contains("modf") {
            out += "float modf(float x,out float whole){whole=trunc(x);return x-whole;}\n";
        }
        for p in &stage.pieces {
            if p.words[0] == "struct" && program.fields.iter().any(|f| f.kind == p.words[1]) {
                continue; // Stands in front of the block already.
            }
            let turned = (bit == 1).then(|| finest(&p.words));
            let source = turned.as_ref().unwrap_or(&p.words);
            let mut words = if p.function {
                halves(source, &known, &bools, &single)
            } else {
                source.clone()
            };
            for w in &mut words {
                match w.as_str() {
                    "gl_FragColor" => *w = "fragColour".into(),
                    "gl_VertexID" => *w = "gl_VertexIndex".into(),
                    "gl_InstanceID" => *w = "gl_InstanceIndex".into(),
                    "main" if bit == 1 => *w = "stage".into(),
                    _ => {}
                }
            }
            out += &join(&words);
        }
        if bit == 1 {
            // Rows run downwards here. Turned upside down, every picture lies
            // in memory as the shaders expect it; the screen itself does not.
            // Depth runs from 0 here, and from -1 in every matrix of three.js.
            out += &format!(
                "void main(){{\n{setup}stage();\ngl_Position.y=gl_Position.y*UPSIDE;\ngl_Position.z=.5*(gl_Position.z+gl_Position.w);\n}}\n"
            );
        }
        texts.push(out);
    }
    let fragment = texts.pop().unwrap_or_default();
    let vertex = texts.pop().unwrap_or_default();
    Ok(Pair {
        vertex,
        fragment,
        program,
    })
}

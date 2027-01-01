use crate::spec::{BinaryOp, ParsedOperation, ParsedSpec, Rule, StateField, UnaryOp};
use indexmap::IndexMap;
use std::collections::BTreeSet;
use std::fmt::Write as _;

#[derive(Debug)]
pub struct GenerateError(String);
impl std::fmt::Display for GenerateError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.0) }}
impl std::error::Error for GenerateError {}

pub fn generate(parsed: &ParsedSpec) -> Result<String, GenerateError> {
    validate_identifiers(parsed)?;
    let type_path = &parsed.spec.target.rust_type;
    let mut out = String::new();
    writeln!(out,"// Generated from the formal specification for {}.",parsed.spec.module).unwrap();
    writeln!(out, "use {type_path};\n").unwrap();
    writeln!(out,"#[cfg(test)]\nmod generated_spec_tests {{\n    use super::*;\n").unwrap();
    writeln!(out, "    #[test]\n    fn generated_contract_scenarios() {{").unwrap();
    writeln!(out,"        let mut sut: {type_path} = {};",parsed.spec.constructor.rust).unwrap(); // Constructed obj

    for (name, field) in &parsed.spec.state {
        let observed = observe_expr(name, field);
        let initial = yaml_literal(&field.initial).map_err(|e| GenerateError(format!("state.{name}.initial: {e}")))?;
        writeln!(out,"        // Abstract state {name}: {}.",field.rust_type).unwrap();
        writeln!(out,"        assert_eq!({observed}, {initial}, \"initial state for {name}\");").unwrap(); // inital inti value asserts
    }

    write_assertions(&mut out, &parsed.invars, parsed, &IndexMap::new(), 8)?; // write asserts for the invariablers
    for (i, _) in parsed.ops.keys().enumerate() { writeln!(out, "        let mut __calls_{i} = 0usize;").unwrap();}

    for round in 0..3 {
        writeln!(out, "\n        // Scenario pass {}.", round + 1).unwrap();
        for (i, (name, op)) in parsed.ops.iter().enumerate() { emit_operation(&mut out, i, name, op, parsed)?;}
    }
    for (i, name) in parsed.ops.keys().enumerate() { writeln!(out, "        assert!(__calls_{i} > 0, \"no valid generated input reached operation {name}\");").unwrap();} // Asserts to check the ops were called atleast once
    writeln!(out, "    }}\n}}\n").unwrap();
    Ok(out)
}


fn write_assertions(out: &mut String,rules: &[Rule],parsed: &ParsedSpec,locals: &IndexMap<String, String>,indent: usize) -> Result<(), GenerateError> {
    let pad = " ".repeat(indent);
    for rule in rules {
        writeln!(out, "{pad}assert!({}, \"invariant failed\");",render_rule(rule, parsed, locals, false)?).unwrap();
    }
    Ok(())
}

fn render_old(rule: &Rule,parsed: &ParsedSpec,locals: &IndexMap<String, String>) -> Result<String, GenerateError> {
    match rule {
        Rule::Name(name) => {
            if locals.contains_key(name) || parsed.spec.state.contains_key(name) { Ok(format!("__old_{name}"))}
            else { Err(GenerateError(format!("old() references undeclared name '{name}'"))) }
        },
        Rule::Old(inner) => render_old(inner, parsed, locals),
        Rule::Bool(value) => Ok(value.to_string()),
        Rule::Integer(value) => Ok(value.to_string()),
        Rule::Unary { op, value } => Ok(format!("({}{})",unary_symbol(*op),render_old(value, parsed, locals)?)),
        Rule::Binary { op, left, right } => Ok(format!("({} {} {})",render_old(left, parsed, locals)?,binary_symbol(*op),render_old(right, parsed, locals)?)),
    }
}

fn render_name(name: &str,parsed: &ParsedSpec,locals: &IndexMap<String, String>,old: bool) -> Result<String, GenerateError> {
    if old { return Ok(format!("__old_{name}")); }
    if let Some(local) = locals.get(name) { return Ok(local.clone()); }
    if let Some(field) = parsed.spec.state.get(name) { return Ok(observe_expr(name, field));}
    Err(GenerateError(format!("rule references '{name}', which is neither an operation argument nor a declared state field")))
}

fn render_rule(rule: &Rule,parsed: &ParsedSpec,locals: &IndexMap<String, String>,old: bool) -> Result<String, GenerateError> {
    match rule {
        Rule::Bool(value) => Ok(value.to_string()),
        Rule::Integer(value) => Ok(value.to_string()),
        Rule::Name(name) => render_name(name, parsed, locals, old),
        Rule::Old(inner) => render_old(inner, parsed, locals),
        Rule::Unary { op, value } => Ok(format!("({}{})",unary_symbol(*op),render_rule(value, parsed, locals, old)?)),
        Rule::Binary { op, left, right } => Ok(format!("({} {} {})",render_rule(left, parsed, locals, old)?,binary_symbol(*op),render_rule(right, parsed, locals, old)?)),
    }
}

fn observe_expr(name: &str, field: &StateField) -> String {
    field.observe.as_deref().unwrap_or("sut.{field}").replace("{sut}", "sut").replace("{field}", name)
}

fn validate_identifiers(parsed: &ParsedSpec) -> Result<(), GenerateError> {
    for (op, spec) in &parsed.ops {
        validate_ident(op, "operation name")?;
        validate_ident(&spec.rust_method, "Rust method")?;
        for arg in spec.args.keys() { validate_ident(arg, "argument name")?; }
        for arg in spec.args.keys() { if parsed.spec.state.contains_key(arg) { return Err(GenerateError(format!( "Operation: '{op}' arg: '{arg}' conflicts with declared state field" ))); } }
    }
    for name in parsed.spec.state.keys() { validate_ident(name, "state name")?; }
    Ok(())
}

fn unary_symbol(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Not => "!",
        UnaryOp::Neg => "-",
    }
}

fn binary_symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Or => "||",
        BinaryOp::And => "&&",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
    }
}

fn yaml_literal(value: &serde_yaml::Value) -> Result<String, String> {
    use serde_yaml::Value;
    match value {
        Value::Null => Ok("()".into()),
        Value::Bool(v) => Ok(v.to_string()),
        Value::Number(v) => Ok(v.to_string()),
        Value::String(v) => Ok(format!("{:?}", v)),
        _ => Err("Init state has to be Nul,bool,number or str".into()),
    }
}

fn validate_ident(name: &str, kind: &str) -> Result<(), GenerateError> {
    let mut chars = name.chars();
    let valid = chars.next().is_some_and(|first| first == '_' || first.is_ascii_alphabetic()) && chars.all(|character| character == '_' || character.is_ascii_alphanumeric());
    let keyword = matches!(name,"as" | "break"  | "const"  | "continue"  | "crate"  | "else"  | "enum"  | "extern"  | "false"  | "fn"  | "for"  | "if"  | "impl"  | "in"  | "let"  | "loop"  | "match"  | "mod"  | "move"  | "mut"  | "pub"  | "ref"  | "return"  | "self"  | "Self"  | "static"  | "struct"  | "super"  | "trait"  | "true"  | "type"  | "unsafe"  | "use"  | "where"  | "while"  | "async"  | "await"  | "dyn");
    if valid && !keyword { Ok(())}
    else { Err(GenerateError(format!("{kind} '{name}' is not a usable Rust identifier")))}
}


fn candidate_values(ty: &str) -> Option<Vec<String>> {
    let vals = |bits: u32, signed: bool| {
        let n = if signed { bits - 1 } else { bits };
        let mut ret = vec!["0".to_string()];
        ret.extend((0..n).map(|x| (1u128 << x).to_string()));
        if signed { ret.extend((0..n).map(|x| format!("-{}", 1u128 << x))); }
        ret
    };
    Some(match ty {
        "i8" => vals(8, true),
        "i16" => vals(16, true),
        "i32" => vals(32, true),
        "i64" => vals(64, true),
        "i128" => vals(128, true),
        "isize" => vals(isize::BITS, true),
        "u8" => vals(8, false),
        "u16" => vals(16, false),
        "u32" => vals(32, false),
        "u64" => vals(64, false),
        "u128" => vals(128, false),
        "usize" => vals(usize::BITS, false),
        "bool" => vec!["false".to_string(), "true".to_string()],
        _ => return None,
    })
}

fn combinations(args: &[(String, Vec<String>)], limit: usize) -> Vec<Vec<String>> {
    let mut res = vec![Vec::new()];
    for (_, values) in args {
        if res.len().saturating_mul(values.len()) > limit { return Vec::new(); }
        res = res.into_iter().flat_map(|prefix| {
            values.iter().map(move |value| {
                let mut z = prefix.clone();
                z.push(value.to_string());
                z 
            })
        }).collect();
    }
    res
}

fn render_post_rule(rule: &Rule,parsed: &ParsedSpec,locals: &IndexMap<String, String>) -> Result<String, GenerateError> {
    match rule {
        Rule::Old(inner) => render_old(inner, parsed, locals),
        Rule::Bool(value) => Ok(value.to_string()),
        Rule::Integer(value) => Ok(value.to_string()),
        Rule::Name(name) => render_name(name, parsed, locals, false),
        Rule::Unary { op, value } => Ok(format!("({}{})",unary_symbol(*op),render_post_rule(value, parsed, locals)?)),
        Rule::Binary { op, left, right } => Ok(format!("({} {} {})",render_post_rule(left, parsed, locals)?,binary_symbol(*op),render_post_rule(right, parsed, locals)?)),
    }
}

fn collect_old_names(rule: &Rule, in_old: bool, names: &mut BTreeSet<String>) {
    match rule {
        Rule::Name(name) if in_old => {names.insert(name.clone());}
        Rule::Old(inner) => collect_old_names(inner, true, names),
        Rule::Unary { value, .. } => collect_old_names(value, in_old, names),
        Rule::Binary { left, right, .. } => {
            collect_old_names(left, in_old, names);
            collect_old_names(right, in_old, names);
        }
        Rule::Bool(_) | Rule::Integer(_) | Rule::Name(_) => {}
    }
}

fn emit_operation(out: &mut String,index: usize,name: &str,operation: &ParsedOperation,parsed: &ParsedSpec) -> Result<(), GenerateError> {
    let candidates = operation.args.iter().map(|(arg, ty)| {Ok((arg.clone(), candidate_values(ty).ok_or_else(|| {GenerateError(format!("operation {name}: unsupported argument type '{ty}' for '{arg}'"))})?))}).collect::<Result<Vec<_>, GenerateError>>()?;
    let combinations = combinations(&candidates, 256);
    if combinations.is_empty() { return Err(GenerateError(format!("Op {name}: args candidate combinations exceeded 256 case limit")));}
    for (case_index, values) in combinations.iter().enumerate() {
        writeln!(out,"\n        // {name}, candidate set {}.",case_index + 1).unwrap();
        let mut locals = IndexMap::new();
        for ((arg, _), value) in candidates.iter().zip(values) {
            writeln!(out, "        let {arg} = {value};").unwrap();
            locals.insert(arg.clone(), arg.clone());
        }
        let mut old_names = BTreeSet::new();
        for rule in operation.requires.iter().chain(operation.ensures.iter()) { collect_old_names(rule, false, &mut old_names);}
        for state_name in parsed.spec.state.keys().filter(|name| old_names.contains(*name)){ writeln!(out,"        let __old_{state_name} = {};",observe_expr(state_name, &parsed.spec.state[state_name])).unwrap(); }
        for (arg, _) in candidates.iter().filter(|(arg, _)| old_names.contains(arg)) { writeln!(out, "        let __old_{arg} = {arg};").unwrap(); }
        let requires = operation.requires.iter().map(|rule| render_rule(rule, parsed, &locals, false)).collect::<Result<Vec<_>, _>>()?;
        if !requires.is_empty() { writeln!(out, "        if {} {{", requires.join(" && ")).unwrap(); }
        let indent = if requires.is_empty() { 8 } else { 12 };
        let pad = " ".repeat(indent);
        let args = operation.args.keys().cloned().collect::<Vec<_>>().join(", ");
        writeln!(out, "{pad}sut.{}({args});", operation.rust_method).unwrap();
        let ensures = operation.ensures.iter().map(|rule| render_post_rule(rule, parsed, &locals)).collect::<Result<Vec<_>, _>>()?;
        for assertion in ensures {writeln!(out,"{pad}assert!({assertion}, \"postcondition failed for {name}\");").unwrap();}
        write_assertions(out, &parsed.invars, parsed, &locals, indent)?;
        writeln!(out, "{pad}__calls_{index} += 1;").unwrap();
        if !requires.is_empty() { writeln!(out, "        }}").unwrap(); }
    }
    Ok(())
}
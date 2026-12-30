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


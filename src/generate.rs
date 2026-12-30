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
    writeln!(out,"// Preconditions guard calls; invalid-input behavior is intentionally unspecified.\n").unwrap();
    writeln!(out, "use {type_path};\n").unwrap();
    writeln!(out,"#[cfg(test)]\nmod generated_spec_tests {{\n    use super::*;\n").unwrap();
    writeln!(out, "    #[test]\n    fn generated_contract_scenarios() {{").unwrap();
    writeln!(out,"        let mut sut: {type_path} = {};",parsed.spec.constructor.rust).unwrap();

    for (name, field) in &parsed.spec.state {
        let observed = observe_expr(name, field);
        let initial = yaml_literal(&field.initial).map_err(|e| GenerateError(format!("state.{name}.initial: {e}")))?;
        writeln!(out,"        // Abstract state {name}: {}.",field.rust_type).unwrap();
        writeln!(out,"        assert_eq!({observed}, {initial}, \"initial state for {name}\");").unwrap();
    }

    write_assertions(&mut out, &parsed.invars, parsed, &IndexMap::new(), 8)?;
    for (index, _) in parsed.ops.keys().enumerate() { writeln!(out, "        let mut __calls_{index} = 0usize;").unwrap();}

    for round in 0..3 {
        writeln!(out, "\n        // Scenario pass {}.", round + 1).unwrap();
        for (index, (name, operation)) in parsed.ops.iter().enumerate() { emit_operation(&mut out, index, name, operation, parsed)?;}
    }

    for (index, name) in parsed.ops.keys().enumerate() { writeln!(out, "        assert!(__calls_{index} > 0, \"no valid generated input reached operation {name}\");").unwrap();}
    writeln!(out, "    }}\n}}\n").unwrap();
    Ok(out)
}

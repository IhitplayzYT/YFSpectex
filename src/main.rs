use std::error::Error;
mod helper;
mod spec;

fn main() -> Result<(),Box<dyn Error>> {
    let clargs = helper::Helper::CLI::parse_args()?;
    let parsed = spec::load(&clargs.spec_path)?;
    if clargs.dbg { println!("{parsed:#?}"); }
    else { println!("Parsed spec '{}' for {}: {} operation(s)",parsed.spec.module,parsed.spec.target.rust_type,parsed.ops.len()); }
    Ok(())
}

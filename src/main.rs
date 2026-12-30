use std::error::Error;
mod generate;
mod helper;
mod spec;

fn main() -> Result<(),Box<dyn Error>> {
    let clargs = helper::Cli::parse_args()?;
    let parsed = spec::load(&clargs.spec_path)?;
    let generated = generate::generate(&parsed)?;
    if let Some(parent) = clargs.output_path.parent().filter(|path| !path.as_os_str().is_empty()){ std::fs::create_dir_all(parent)?; }
    std::fs::write(&clargs.output_path, generated)?;
    if clargs.dbg { println!("{parsed:#?}"); }
    println!("Generated tests for '{}' at {}",parsed.spec.module,clargs.output_path.display());
    Ok(())
}

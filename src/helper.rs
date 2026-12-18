use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Cli {
    pub dbg: bool,
    pub spec_path: PathBuf, // Where the spec file is located 
    pub output_path: PathBuf, // Where the egenrated test will b e outputted
}

impl Cli {
    pub fn new() -> Self{
        Self {dbg: false,spec_path: PathBuf::from("sample.yml"),output_path: PathBuf::from("tests/generated_spec_tests.rs")}
    }

    pub fn parse_args() -> Result<Self, String> {
        let mut cli = Cli::new();
        let mut positional_seen = false;
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-d" | "--debug" | "-D" => cli.dbg = true,
                "-o" | "--output" => {cli.output_path = PathBuf::from(args.next().ok_or_else(|| format!("{arg} requires a path"))?);}
                "-h" | "--help" | "-H" => {
                    println!("Usage: YFSpectex [--debug] [--output PATH] [SPEC.yml]\nDefaults: sample.yml -> tests/generated_spec_tests.rs.");
                    std::process::exit(0);
                }
                value if value.starts_with('-') => {return Err(format!("unknown option: {value}"));}
                value if !positional_seen => {
                    cli.spec_path = PathBuf::from(value);
                    positional_seen = true;
                }
                value => return Err(format!("unexpected extra argument: {value}")),
            }
        }
        Ok(cli)
    }
}
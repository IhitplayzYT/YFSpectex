pub mod Helper {
    use std::path::PathBuf;

    #[derive(Debug, Clone)]
    pub struct CLI {
        pub dbg: bool,
        pub spec_path: PathBuf,
    }

    impl CLI {
        pub fn parse_args() -> Result<Self, String> {
            let mut cli = Self {dbg: false,spec_path: PathBuf::from("sample.yml")};
            let mut positional_seen = false;
            let mut args = std::env::args().skip(1);
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "-d" | "--debug" | "-D" => cli.dbg = true,
                    "-h" | "--help" | "-H" => {
                        println!("Usage: YFSpectex [--debug] [SPEC.yml]\nDefaults to sample.yml.");
                        std::process::exit(0);
                    }
                    value if value.starts_with('-') => {
                        return Err(format!("unknown option: {value}"));
                    },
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
}

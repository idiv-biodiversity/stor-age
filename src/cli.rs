use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::builder::{
    EnumValueParser, NonEmptyStringValueParser, PossibleValue,
};
use clap::value_parser;
use clap::{Arg, ArgAction, Command, ValueEnum};
use clap::{crate_description, crate_name, crate_version};

// ----------------------------------------------------------------------------
// CLI definition
// ----------------------------------------------------------------------------

pub fn build(stdin_terminal: bool) -> Command {
    let age = Arg::new("age")
        .help("threshold in days")
        .long_help("Specify thresholds in days.")
        .action(ArgAction::Append)
        .required(true)
        .value_parser(value_parser!(u64));

    let debug = Arg::new("debug")
        .long("debug")
        .long_help(
"Adds very verbose output useful for debugging. Implies `--progress`."
        )
        .action(ArgAction::SetTrue)
        .hide_short_help(true);

    let progress = Arg::new("progress")
        .long("progress")
        .hide_short_help(true)
        .action(ArgAction::SetTrue)
        .help("show progress messages")
        .long_help("Show progress message for each directory.")
        .display_order(3);

    let dir = Arg::new("dir")
        .help("input directories")
        .long_help(
"The input directories for which to gather information. If none are given, \
 directories are read from standard input. This way, this tool can be used in \
 pipes that get their input from e.g. `find`.",
        )
        .action(ArgAction::Append)
        .required(stdin_terminal)
        .last(true)
        .value_parser(is_dir);

    let output_format = Arg::new("output-format")
        .short('f')
        .long("output-format")
        .visible_alias("format")
        .help_heading("Report Options")
        .help("output format")
        .long_help(
"Specify output format of the report. `prometheus` uses the Prometheus \
 metric exposition format. `oneline` is intended as machine-readable output \
 that shows a colon (\":\") separated list of age, total, accessed, and \
 modified size in bytes, total, accessed, and modified number of files, \
 followed by the directory. `table` (cargo feature, enabled by default) shows \
 a pretty-printed table, while `markdown` (also the `table` cargo feature) \
 shows a markdown-formatted table that can be rendered by pandoc, GitHub, and \
 GitLab."
        )
        .action(ArgAction::Append)
        .ignore_case(true)
        .value_parser(EnumValueParser::<OutputFormat>::new())
        .display_order(1);

    let output_format = if cfg!(feature = "table") {
        output_format.default_value("table")
    } else {
        output_format.required(true)
    };

    let output_path = Arg::new("output-path")
        .short('o')
        .long("output-path")
        .visible_alias("output")
        .help_heading("Report Options")
        .help("output path")
        .long_help("Specify output path of the report.")
        .action(ArgAction::Append)
        .value_name("/path/to/file")
        .value_parser(value_parser!(OutputPath))
        .display_order(1);

    let help = Arg::new("help")
        .short('?')
        .long("help")
        .help("print help (use --help to see all options)")
        .long_help("Print help.")
        .action(ArgAction::Help);

    let version = Arg::new("version")
        .long("version")
        .long_help("Print version.")
        .hide_short_help(true)
        .action(ArgAction::Version);

    Command::new(crate_name!())
        .version(crate_version!())
        .about(crate_description!())
        .arg(age)
        .arg(dir)
        .arg(debug)
        .arg(exclude_arg())
        .arg(output_format)
        .arg(output_path)
        .arg(progress)
        .args(conditional_compilation_args())
        .disable_help_flag(true)
        .disable_version_flag(true)
        .arg(help)
        .arg(version)
}

fn exclude_arg() -> Arg {
    Arg::new("exclude")
        .long("exclude")
        .value_name("GLOB")
        .help("skip matching directories (repeatable)")
        .long_help(
"Skip input directories and subdirectories matching a glob. Match directory \
 names at any depth, paths as supplied, or paths relative to each input \
 directory. Use * within a component and ** to match across directories. \
 Quote the glob to prevent shell expansion. Repeat to exclude more patterns."
        )
        .action(ArgAction::Append)
        .value_parser(NonEmptyStringValueParser::new())
        .display_order(2)
}

fn conditional_compilation_args() -> Vec<Arg> {
    vec![
        #[cfg(target_family = "unix")]
        Arg::new("one-file-system")
            .short('x')
            .long("one-file-system")
            .action(ArgAction::SetTrue)
            .help("do not cross file system boundaries")
            .long_help(
"Do not cross file system boundaries, i.e. skip files and directories on \
 different file systems than the directory being scanned."
            )
            .display_order(1),

        #[cfg(feature = "storage-scale")]
        Arg::new("storage-scale")
            .long("storage-scale")
            .conflicts_with("exclude")
            .visible_aliases(["gpfs", "spectrum-scale"])
            .action(ArgAction::SetTrue)
            .help_heading("IBM Storage Scale Options")
            .help("use mmapplypolicy instead of universal directory traversal")
            .long_help(
"On IBM Storage Scale file systems exists a dedicated command that allows \
 more efficient file system traversal, called `mmapplypolicy`. Using this \
 flag forces the usage of this command over the universal directory \
 traversal. At the time of this writing, according to IBM Storage Scale \
 documentation, only the super-user `root` may use the `mmapplypolicy` \
 command.",
            ),

        #[cfg(feature = "storage-scale")]
        Arg::new("storage-scale-N")
            .long("storage-scale-N")
            .conflicts_with("exclude")
            .visible_aliases(["gpfs-N", "spectrum-scale-N"])
            .action(ArgAction::Set)
            .help_heading("IBM Storage Scale Options")
            .help("use for mmapplypolicy -N argument")
            .long_help(
"Specify list of nodes to use with `mmapplypolicy -N`. For detailed \
 information, see `man mmapplypolicy`. Implies `--storage-scale`.",
            )
            .value_name("all|mount|Node,...|NodeFile|NodeClass"),

        #[cfg(feature = "storage-scale")]
        Arg::new("storage-scale-g")
            .long("storage-scale-g")
            .conflicts_with("exclude")
            .visible_aliases(["gpfs-g", "spectrum-scale-g"])
            .help_heading("IBM Storage Scale Options")
            .help("use for mmapplypolicy -g argument")
            .long_help(
"Specify global work directory to use with `mmapplypolicy -g`. For detailed \
 information, see `man mmapplypolicy`. Implies `--storage-scale`.",
            )
            .action(ArgAction::Set)
            .value_name("dir")
            .value_parser(is_dir),

        #[cfg(feature = "storage-scale")]
        Arg::new("storage-scale-s")
            .long("storage-scale-s")
            .conflicts_with("exclude")
            .visible_aliases(["gpfs-s", "spectrum-scale-s"])
            .help_heading("IBM Storage Scale Options")
            .help("use for mmapplypolicy -s argument and policy output")
            .long_help(
"Specify local work directory to use with `mmapplypolicy -s`. Also, the \
 output of the LIST policies will be written to this directory temporarily \
 before being processed by this tool. Defaults to the system temporary \
 directory. This might be too small for large directories, e.g. more than 30 \
 GiB are needed for a directory with 180 million files. For detailed \
 information about the `-s` argument, see `man mmapplypolicy`. Implies \
 `--storage-scale`.",
            )
            .action(ArgAction::Set)
            .value_name("dir")
            .value_parser(is_dir),
    ]
}

fn is_dir(s: &str) -> Result<String, String> {
    let path = Path::new(&s);

    if !path.exists() {
        Err(format!("does not exist: {}", path.display()))
    } else if !path.is_dir() {
        Err(format!("is not a directory: {}", path.display()))
    } else if let Err(error) = fs::read_dir(path) {
        Err(error.to_string())
    } else {
        Ok(String::from(s))
    }
}

// ----------------------------------------------------------------------------
// output format enum
// ----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    #[cfg(feature = "table")]
    Markdown,
    Oneline,
    Prometheus,
    #[cfg(feature = "table")]
    Table,
}

impl OutputFormat {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            #[cfg(feature = "table")]
            Self::Markdown => "markdown",
            Self::Oneline => "oneline",
            Self::Prometheus => "prometheus",
            #[cfg(feature = "table")]
            Self::Table => "table",
        }
    }
}

impl ValueEnum for OutputFormat {
    fn value_variants<'a>() -> &'a [Self] {
        &[
            #[cfg(feature = "table")]
            Self::Markdown,
            Self::Oneline,
            Self::Prometheus,
            #[cfg(feature = "table")]
            Self::Table,
        ]
    }

    fn to_possible_value<'a>(&self) -> Option<PossibleValue> {
        Some(PossibleValue::new(self.name()))
    }
}

impl FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.to_lowercase();
        let s = s.as_str();

        match s {
            #[cfg(feature = "table")]
            "markdown" => Ok(Self::Markdown),
            "oneline" => Ok(Self::Oneline),
            "prometheus" => Ok(Self::Prometheus),
            #[cfg(feature = "table")]
            "table" => Ok(Self::Table),
            _ => Err(String::from("invalid output")),
        }
    }
}

// ----------------------------------------------------------------------------
// output path enum
// ----------------------------------------------------------------------------

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub enum OutputPath {
    #[default]
    Stdout,
    Path(PathBuf),
}

impl From<&str> for OutputPath {
    fn from(s: &str) -> Self {
        match s {
            "-" => Self::Stdout,
            s => Self::Path(PathBuf::from(s)),
        }
    }
}

// ----------------------------------------------------------------------------
// tests
// ----------------------------------------------------------------------------

#[cfg(test)]
mod test {
    #[test]
    fn verify_cli() {
        super::build(true).debug_assert();
    }
}

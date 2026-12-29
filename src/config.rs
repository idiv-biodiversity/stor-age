use std::path::Path;

use anyhow::{Context, Result};
use clap::ArgMatches;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use itertools::{
    EitherOrBoth::{Both, Left, Right},
    Itertools,
};

use crate::cli::{OutputFormat, OutputPath};

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug)]
pub struct Config {
    pub debug: bool,
    pub progress: bool,
    pub ages_in_days: Vec<u64>,
    pub outputs: Vec<(OutputFormat, OutputPath)>,
    pub one_file_system: bool,
    exclude: GlobSet,

    #[cfg(feature = "storage-scale")]
    pub storage_scale: bool,

    #[cfg(feature = "storage-scale")]
    pub storage_scale_nodes: Option<String>,

    #[cfg(feature = "storage-scale")]
    pub storage_scale_global_work_dir: Option<String>,

    #[cfg(feature = "storage-scale")]
    pub storage_scale_local_work_dir: Option<String>,
}

impl Config {
    pub fn excluded(&self, path: &Path, root: &Path) -> bool {
        !self.exclude.is_empty()
            && (self.exclude.is_match(path)
                || path.file_name().is_some_and(|n| self.exclude.is_match(n))
                || path.strip_prefix(root).is_ok_and(|relative| {
                    !relative.as_os_str().is_empty()
                        && self.exclude.is_match(relative)
                }))
    }

    /// Returns configuration from `clap` arguments.
    ///
    /// # Errors
    ///
    /// Returns an error if an exclusion glob is invalid.
    ///
    /// # Panics
    ///
    /// Panics if required arguments are not present.
    pub fn from_args(args: &ArgMatches) -> Result<Self> {
        let mut exclude = GlobSetBuilder::new();
        for pattern in args.get_many::<String>("exclude").unwrap_or_default() {
            exclude.add(
                GlobBuilder::new(pattern)
                    .literal_separator(true)
                    .build()
                    .context("invalid --exclude pattern")?,
            );
        }

        let mut ages_in_days: Vec<u64> = args
            .get_many::<u64>("age")
            .expect("age is required")
            .copied()
            .collect();
        ages_in_days.sort_unstable();
        ages_in_days.dedup();

        let output_formats = args
            .get_many::<OutputFormat>("output-format")
            .expect("format is required or has default");

        let output_paths = args
            .get_many::<OutputPath>("output-path")
            .unwrap_or_default();

        let outputs = output_formats
            .zip_longest(output_paths)
            .map(|pair| match pair {
                Both(format, path) => (*format, path.clone()),
                Left(format) => (*format, OutputPath::default()),
                Right(path) => {
                    panic!("output path {path:?} without output format")
                }
            })
            .collect();

        let debug = args.get_flag("debug");
        let progress = args.get_flag("progress") || debug;

        let one_file_system =
            args.try_contains_id("one-file-system").unwrap_or_default()
                && args.get_flag("one-file-system");

        Ok(Self {
            debug,
            progress,
            ages_in_days,
            outputs,

            one_file_system,
            exclude: exclude.build().context("invalid --exclude patterns")?,

            #[cfg(feature = "storage-scale")]
            storage_scale: args.get_flag("storage-scale")
                || args.contains_id("storage-scale-N")
                || args.contains_id("storage-scale-g")
                || args.contains_id("storage-scale-s"),

            #[cfg(feature = "storage-scale")]
            storage_scale_nodes: args
                .get_one::<String>("storage-scale-N")
                .cloned(),

            #[cfg(feature = "storage-scale")]
            storage_scale_global_work_dir: args
                .get_one::<String>("storage-scale-g")
                .cloned(),

            #[cfg(feature = "storage-scale")]
            storage_scale_local_work_dir: args
                .get_one::<String>("storage-scale-s")
                .cloned(),
        })
    }
}

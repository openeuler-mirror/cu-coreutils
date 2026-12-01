use std::path::Path;
use utilslib::fs::metadata::FileMetadata;
use utilslib::fs::utils;
use super::args::DirArgs;

pub fn display_entry(path: &Path, args: &DirArgs, is_last: bool) -> Result<(), Box<dyn std::error::Error>> { todo!() }

fn display_long_format(path: &Path, args: &DirArgs) -> Result<(), Box<dyn std::error::Error>> { todo!() }

pub fn sort_entries(entries: &mut [std::fs::DirEntry], args: &DirArgs) { todo!() }

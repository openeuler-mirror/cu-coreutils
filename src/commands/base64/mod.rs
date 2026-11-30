// mod.rs
mod args;
pub use args::Base64Args;
use utilslib::command::Command;
use std::error::Error;
use std::fs;
use std::io::{self, Read, Write};
use base64::{Engine as _, engine::general_purpose};

pub struct Base64Command;

impl Command for Base64Command {
    type Args = Base64Args;
    
    fn execute(args: Self::Args) -> Result<(), Box<dyn Error>> { todo!() }
}


#[cfg(test)]
mod test;
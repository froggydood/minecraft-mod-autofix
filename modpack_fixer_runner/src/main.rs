use std::path::PathBuf;

use clap::Parser;

use crate::{config::CliConfig, minecraft_launcher::launch_minecraft};

mod config;
mod minecraft;
mod minecraft_launcher;
mod util;

fn main() {
    let config = CliConfig::parse();
    launch_minecraft(
        &PathBuf::from(config.minecraft_dir),
        &PathBuf::from(config.instance_dir),
        &PathBuf::from(config.java_dir.unwrap_or(String::from("java"))),
        config.minecraft_version,
        config.memory,
    )
    .unwrap();
}

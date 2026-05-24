use crate::util::Memory;

#[derive(Clone, clap::Parser, Debug)]
pub struct CliConfig {
    #[clap(long, default_value = "6492")]
    pub port: u16,

    #[clap(long, default_value = "localhost")]
    pub host: String,

    #[clap(long)]
    pub java_dir: Option<String>,

    #[clap(long)]
    pub minecraft_dir: String,

    #[clap(long)]
    pub instance_dir: String,

    #[clap(long)]
    pub minecraft_version: String,

    #[clap(long)]
    pub memory: Memory,
}

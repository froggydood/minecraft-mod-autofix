use std::pin::Pin;

use crate::minecraft_launcher::MinecraftLauncher;

pub struct ModrinthLauncher {
    instance_path: String,
    modrinth_path: String,
}

impl ModrinthLauncher {
    pub fn new(instance_path: String, modrinth_path: String) -> Self {
        Self {
            instance_path,
            modrinth_path,
        }
    }
}

impl MinecraftLauncher for ModrinthLauncher {
    fn launch(&self) -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
        Box::pin(async { Ok(()) })
    }
    fn close(&self) -> Pin<Box<dyn Future<Output = Result<(), String>>>> {
        Box::pin(async { Ok(()) })
    }
}

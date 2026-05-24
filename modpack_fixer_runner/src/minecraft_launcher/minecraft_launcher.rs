use std::pin::Pin;

pub trait MinecraftLauncher {
    fn launch(&self) -> Pin<Box<dyn Future<Output = Result<(), String>>>>;
    fn close(&self) -> Pin<Box<dyn Future<Output = Result<(), String>>>>;
}

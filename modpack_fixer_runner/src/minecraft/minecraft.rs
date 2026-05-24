pub struct Minecraft {
    open: bool,
}

impl Minecraft {
    pub fn new() -> Self {
        Self { open: false }
    }
    pub fn open(&mut self) {
        self.open = true;
    }
}

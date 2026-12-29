use rhai::{Dynamic, Engine};
use std::{cell::Cell, env, fs, path::PathBuf, rc::Rc};

pub struct Config {
    pub line_number: bool,
    pub tab_width: usize,
}

impl Config {
    pub fn new() -> Self {
        Self {
            line_number: false,
            tab_width: 4,
        }
    }
    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let config_path = PathBuf::from(env::var("HOME")?).join(".config/aim/init.rhai");
        if !config_path.exists() {
            return Ok(());
        }
        let config = fs::read_to_string(config_path)?;
        let mut engine = Engine::new();
        let line_number = Rc::new(Cell::new(false));
        let line_number_clone = Rc::clone(&line_number);
        let tab_width = Rc::new(Cell::new(4));
        let tab_width_clone = Rc::clone(&tab_width);
        engine.register_fn("set", move |name: &str, value: Dynamic| match name {
            "line_number" => line_number_clone.set(value.cast::<bool>()),
            "tab_width" => {
                let width = value.cast::<i64>();
                tab_width_clone.set(width as usize);
            }
            _ => {}
        });
        engine.run(&config)?;
        self.line_number = line_number.get();
        self.tab_width = tab_width.get();
        Ok(())
    }
}

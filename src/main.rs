use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode},
};
use std::io::stdout;

struct Cursor {
    x: u16,
    y: u16,
}

impl Cursor {
    fn new() -> Self {
        Self { x: 0, y: 0 }
    }

    fn move_left(&mut self) {
        self.x = self.x.saturating_sub(1);
    }

    fn move_up(&mut self) {
        self.y = self.y.saturating_sub(1);
    }

    fn move_right(&mut self) {
        self.x += 1;
    }

    fn move_down(&mut self) {
        self.y += 1;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cursor = Cursor::new();

    enable_raw_mode()?;

    loop {
        execute!(stdout(), MoveTo(cursor.x, cursor.y))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('h') => cursor.move_left(),
                KeyCode::Char('j') => cursor.move_down(),
                KeyCode::Char('k') => cursor.move_up(),
                KeyCode::Char('l') => cursor.move_right(),
                KeyCode::Char('q') => break,
                _ => {}
            }
        }
    }

    disable_raw_mode()?;

    Ok(())
}

use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use std::io::{self, stdout};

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

enum Mode {
    Normal,
    Insert,
}

impl Mode {
    fn display(&self, cursor: &Cursor) -> io::Result<()> {
        let (_, rows) = size()?;
        let mode_text = match self {
            Mode::Normal => "-- NORMAL --",
            Mode::Insert => "-- INSERT --",
        };
        execute!(stdout(), MoveTo(0, rows - 1))?;
        print!("{}", mode_text);
        execute!(stdout(), MoveTo(cursor.x, cursor.y))?;
        Ok(())
    }
}

struct Editor {
    cursor: Cursor,
    mode: Mode,
}

impl Editor {
    fn new() -> Self {
        Self {
            cursor: Cursor::new(),
            mode: Mode::Normal,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;

    let mut editor = Editor::new();

    enable_raw_mode()?;

    loop {
        execute!(stdout(), MoveTo(editor.cursor.x, editor.cursor.y))?;
        editor.mode.display(&editor.cursor)?;
        if let Event::Key(key) = event::read()? {
            match editor.mode {
                Mode::Normal => match key.code {
                    KeyCode::Char('h') | KeyCode::Left => editor.cursor.move_left(),
                    KeyCode::Char('j') | KeyCode::Down => editor.cursor.move_down(),
                    KeyCode::Char('k') | KeyCode::Up => editor.cursor.move_up(),
                    KeyCode::Char('l') | KeyCode::Right => editor.cursor.move_right(),
                    KeyCode::Char('i') => editor.mode = Mode::Insert,
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                Mode::Insert => match key.code {
                    KeyCode::Left => editor.cursor.move_left(),
                    KeyCode::Down => editor.cursor.move_down(),
                    KeyCode::Up => editor.cursor.move_up(),
                    KeyCode::Right => editor.cursor.move_right(),
                    KeyCode::Esc => editor.mode = Mode::Normal,
                    _ => {}
                },
            }
        }
    }

    disable_raw_mode()?;

    Ok(())
}

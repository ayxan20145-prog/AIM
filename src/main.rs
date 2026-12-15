mod cli;

use clap::Parser;
use cli::Cli;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode, size},
};
use std::{
    fs,
    io::{self, Write, stdout},
    path::PathBuf,
};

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
    fn display(&self) -> io::Result<()> {
        let (_, rows) = size()?;
        let mode_text = match self {
            Mode::Normal => "-- NORMAL --",
            Mode::Insert => "-- INSERT --",
        };
        execute!(stdout(), MoveTo(0, rows - 1))?;
        print!("{}", mode_text);
        Ok(())
    }
}

struct Editor {
    cursor: Cursor,
    mode: Mode,
    lines: Vec<String>,
}

impl Editor {
    fn new() -> Self {
        Self {
            cursor: Cursor::new(),
            mode: Mode::Normal,
            lines: Vec::new(),
        }
    }

    fn clamp_cursor(&mut self) {
        if self.cursor.y as usize >= self.lines.len() {
            self.cursor.y = (self.lines.len().saturating_sub(1)) as u16;
        }

        let line_len = self
            .lines
            .get(self.cursor.y as usize)
            .map(|l| l.len())
            .unwrap_or(0);

        if self.cursor.x as usize > line_len {
            self.cursor.x = line_len as u16;
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();

    execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;

    let mut editor = Editor::new();

    if args.path.is_some() {
        let path = PathBuf::from(args.path.unwrap());
        if path.exists() {
            let content = fs::read_to_string(&path)?;
            editor.lines = content.lines().map(|s| s.to_string()).collect();
        }
    }

    enable_raw_mode()?;

    loop {
        for (i, line) in editor.lines.iter().enumerate() {
            execute!(stdout(), MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
            print!("{}", line);
        }
        execute!(
            stdout(),
            MoveTo(0, editor.lines.len() as u16),
            Clear(ClearType::CurrentLine)
        )?;

        editor.mode.display()?;
        editor.clamp_cursor();
        execute!(stdout(), MoveTo(editor.cursor.x, editor.cursor.y))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Left => editor.cursor.move_left(),
                KeyCode::Down => editor.cursor.move_down(),
                KeyCode::Up => editor.cursor.move_up(),
                KeyCode::Right => editor.cursor.move_right(),
                _ => {}
            }
            editor.clamp_cursor();
            match editor.mode {
                Mode::Normal => match key.code {
                    KeyCode::Char('h') => editor.cursor.move_left(),
                    KeyCode::Char('j') => editor.cursor.move_down(),
                    KeyCode::Char('k') => editor.cursor.move_up(),
                    KeyCode::Char('l') => editor.cursor.move_right(),
                    KeyCode::Char('i') => editor.mode = Mode::Insert,
                    KeyCode::Char('q') => break,
                    _ => {}
                },
                Mode::Insert => match key.code {
                    KeyCode::Char(c) => {
                        while editor.cursor.y as usize >= editor.lines.len() {
                            editor.lines.push(String::new());
                        }

                        let line = &mut editor.lines[editor.cursor.y as usize];

                        if editor.cursor.x as usize > line.len() {
                            editor.cursor.x = line.len() as u16;
                        }

                        line.insert(editor.cursor.x as usize, c);
                        editor.cursor.x += 1;
                    }
                    KeyCode::Backspace => {
                        let x = editor.cursor.x as usize;
                        let y = editor.cursor.y as usize;

                        if y >= editor.lines.len() {
                            continue;
                        }
                        if x > 0 {
                            editor.lines[y].remove(x - 1);
                            editor.cursor.move_left();
                        } else if y > 0 {
                            let current_line = editor.lines.remove(y);
                            editor.cursor.move_up();

                            let prev_line = &mut editor.lines[editor.cursor.y as usize];
                            let prev_len = prev_line.len();
                            prev_line.push_str(&current_line);
                            editor.cursor.x = prev_len as u16;
                        }
                    }
                    KeyCode::Enter => {
                        let x = editor.cursor.x as usize;
                        let y = editor.cursor.y as usize;

                        while y >= editor.lines.len() {
                            editor.lines.push(String::new());
                        }

                        let current_line = &mut editor.lines[y];

                        let new_line = current_line.split_off(x);

                        editor.lines.insert(y + 1, new_line);

                        editor.cursor.x = 0;
                        editor.cursor.y += 1;
                    }
                    KeyCode::Esc => editor.mode = Mode::Normal,
                    _ => {}
                },
            }
        }
    }

    disable_raw_mode()?;

    Ok(())
}

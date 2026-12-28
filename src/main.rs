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
    Command,
}

impl Mode {
    fn display(&self, command: &str) -> io::Result<()> {
        let (_, rows) = size()?;
        execute!(stdout(), MoveTo(0, rows - 1), Clear(ClearType::CurrentLine))?;
        match self {
            Mode::Normal => print!("-- NORMAL --"),
            Mode::Insert => print!("-- INSERT --"),
            Mode::Command => print!(":{}", command),
        }
        io::stdout().flush()?;
        Ok(())
    }
}

struct Editor {
    cursor: Cursor,
    mode: Mode,
    lines: Vec<String>,
    command: String,
    file_path: Option<PathBuf>,
}

impl Editor {
    fn new() -> Self {
        Self {
            cursor: Cursor::new(),
            mode: Mode::Normal,
            lines: Vec::new(),
            command: String::new(),
            file_path: None,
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

    fn run_command(&mut self) -> io::Result<()> {
        let cmd = self.command.trim().to_string();
        let parts: Vec<&str> = cmd.split_whitespace().collect();

        match parts.as_slice() {
            ["q"] => std::process::exit(0),

            ["w"] => {
                if let Some(path) = self.file_path.clone() {
                    let content = self.lines.join("\n");
                    fs::write(path, content)?;
                }
            }

            ["wq"] => {
                if let Some(path) = self.file_path.clone() {
                    let content = self.lines.join("\n");
                    fs::write(path, content)?;
                }

                std::process::exit(0);
            }

            ["e", path] => {
                let content = fs::read_to_string(path)?;
                self.lines = content.lines().map(|s| s.to_string()).collect();
                self.file_path = Some(PathBuf::from(path));
                execute!(stdout(), Clear(ClearType::All))?;
            }
            _ => {}
        }

        Ok(())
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
            editor.file_path = Some(path);
        }
    }

    enable_raw_mode()?;

    loop {
        let digits = editor.lines.len().to_string().len();
        let variable = digits + 1;

        for (i, line) in editor.lines.iter().enumerate() {
            execute!(stdout(), MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
            print!("{:>digits$} {}", i + 1, line);
        }
        execute!(
            stdout(),
            MoveTo(0, editor.lines.len() as u16),
            Clear(ClearType::CurrentLine)
        )?;

        editor.mode.display(&editor.command)?;
        editor.clamp_cursor();
        if matches!(editor.mode, Mode::Command) {
            let (_, rows) = size()?;
            execute!(stdout(), MoveTo(editor.command.len() as u16 + 1, rows - 1))?;
        } else {
            execute!(
                stdout(),
                MoveTo(variable as u16 + editor.cursor.x, editor.cursor.y)
            )?;
        }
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
                    KeyCode::Char(':') => {
                        editor.command.clear();
                        editor.mode = Mode::Command;
                    }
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
                Mode::Command => match key.code {
                    KeyCode::Char(c) => {
                        editor.command.push(c);
                        let (_, rows) = size()?;
                        execute!(
                            stdout(),
                            MoveTo((editor.command.len() + 1) as u16, rows - 1),
                        )?;
                        print!("{}", c);
                    }

                    KeyCode::Backspace => {
                        editor.command.pop();
                    }

                    KeyCode::Enter => {
                        if let Err(e) = editor.run_command() {
                            eprintln!("{}", e);
                        }

                        editor.command.clear();
                        editor.mode = Mode::Normal;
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

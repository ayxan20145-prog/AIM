use crate::config::Config;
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

pub struct Editor {
    cursor: Cursor,
    mode: Mode,
    pub lines: Vec<String>,
    pub command: String,
    pub file_path: Option<PathBuf>,
    pub config: Config,
}

impl Editor {
    pub fn new(config: Config) -> Self {
        Self {
            cursor: Cursor::new(),
            mode: Mode::Normal,
            lines: Vec::new(),
            command: String::new(),
            file_path: None,
            config,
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

    fn run_command(&mut self) -> io::Result<bool> {
        let cmd = self.command.trim().to_string();
        let parts: Vec<&str> = cmd.split_whitespace().collect();

        match parts.as_slice() {
            ["q"] => return Ok(true),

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

                return Ok(true);
            }

            ["e", path] => {
                let content = fs::read_to_string(path)?;
                self.lines = content.lines().map(|s| s.to_string()).collect();
                self.file_path = Some(PathBuf::from(path));
                execute!(stdout(), Clear(ClearType::All))?;
            }
            _ => {}
        }

        Ok(false)
    }

    pub fn run(&mut self) -> io::Result<()> {
        execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))?;

        enable_raw_mode()?;

        loop {
            let digits = self.lines.len().to_string().len();
            let variable = if self.config.line_number {
                digits + 1
            } else {
                0
            };

            for (i, line) in self.lines.iter().enumerate() {
                execute!(stdout(), MoveTo(0, i as u16), Clear(ClearType::CurrentLine))?;
                if self.config.line_number {
                    print!("{:>digits$} {}", i + 1, line);
                } else {
                    print!("{}", line);
                }
            }
            execute!(
                stdout(),
                MoveTo(0, self.lines.len() as u16),
                Clear(ClearType::CurrentLine)
            )?;

            self.mode.display(&self.command)?;
            self.clamp_cursor();
            if matches!(self.mode, Mode::Command) {
                let (_, rows) = size()?;
                execute!(stdout(), MoveTo(self.command.len() as u16 + 1, rows - 1))?;
            } else {
                if self.config.line_number {
                    execute!(
                        stdout(),
                        MoveTo(variable as u16 + self.cursor.x, self.cursor.y)
                    )?;
                } else {
                    execute!(stdout(), MoveTo(self.cursor.x, self.cursor.y))?;
                }
            }
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Left => self.cursor.move_left(),
                    KeyCode::Down => self.cursor.move_down(),
                    KeyCode::Up => self.cursor.move_up(),
                    KeyCode::Right => self.cursor.move_right(),
                    _ => {}
                }
                self.clamp_cursor();
                match self.mode {
                    Mode::Normal => match key.code {
                        KeyCode::Char('h') => self.cursor.move_left(),
                        KeyCode::Char('j') => self.cursor.move_down(),
                        KeyCode::Char('k') => self.cursor.move_up(),
                        KeyCode::Char('l') => self.cursor.move_right(),
                        KeyCode::Char('i') => self.mode = Mode::Insert,
                        KeyCode::Char(':') => {
                            self.command.clear();
                            self.mode = Mode::Command;
                        }
                        _ => {}
                    },
                    Mode::Insert => match key.code {
                        KeyCode::Char(c) => {
                            while self.cursor.y as usize >= self.lines.len() {
                                self.lines.push(String::new());
                            }

                            let line = &mut self.lines[self.cursor.y as usize];

                            if self.cursor.x as usize > line.len() {
                                self.cursor.x = line.len() as u16;
                            }

                            line.insert(self.cursor.x as usize, c);
                            self.cursor.x += 1;
                        }
                        KeyCode::Backspace => {
                            let x = self.cursor.x as usize;
                            let y = self.cursor.y as usize;

                            if y >= self.lines.len() {
                                continue;
                            }
                            if x > 0 {
                                self.lines[y].remove(x - 1);
                                self.cursor.move_left();
                            } else if y > 0 {
                                let current_line = self.lines.remove(y);
                                self.cursor.move_up();

                                let prev_line = &mut self.lines[self.cursor.y as usize];
                                let prev_len = prev_line.len();
                                prev_line.push_str(&current_line);
                                self.cursor.x = prev_len as u16;
                            }
                        }
                        KeyCode::Enter => {
                            let x = self.cursor.x as usize;
                            let y = self.cursor.y as usize;

                            while y >= self.lines.len() {
                                self.lines.push(String::new());
                            }

                            let current_line = &mut self.lines[y];

                            let new_line = current_line.split_off(x);

                            self.lines.insert(y + 1, new_line);

                            self.cursor.x = 0;
                            self.cursor.y += 1;
                        }
                        KeyCode::Tab => {
                            let y = self.cursor.y as usize;

                            while y >= self.lines.len() {
                                self.lines.push(String::new());
                            }

                            let line = &mut self.lines[y];

                            let mut tab = String::new();
                            for _ in 0..self.config.tab_width {
                                tab.push(' ');
                            }

                            line.insert_str(self.cursor.x as usize, &tab);

                            self.cursor.x += tab.len() as u16;
                        }
                        KeyCode::Esc => self.mode = Mode::Normal,
                        _ => {}
                    },
                    Mode::Command => match key.code {
                        KeyCode::Char(c) => {
                            self.command.push(c);
                            let (_, rows) = size()?;
                            execute!(stdout(), MoveTo((self.command.len() + 1) as u16, rows - 1),)?;
                            print!("{}", c);
                        }

                        KeyCode::Backspace => {
                            self.command.pop();
                        }

                        KeyCode::Enter => {
                            match self.run_command() {
                                Ok(true) => break,
                                Ok(false) => {}
                                Err(e) => eprintln!("{}", e),
                            }

                            self.command.clear();
                            self.mode = Mode::Normal;
                        }

                        KeyCode::Esc => self.mode = Mode::Normal,

                        _ => {}
                    },
                }
            }
        }

        disable_raw_mode()?;

        Ok(())
    }
}

use std::io::{self, Write};
use std::time::Duration;
use colored::Colorize;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, ClearType},
};

/// Full-session TUI: linear scrollable output + fixed 3-line footer.
///
/// Raw mode is enabled once at `Tui::start()` and restored on `Drop`.
/// All game output routes through `tui.println()` — it is printed
/// linearly so the terminal's native scrollback buffer captures it.
/// Shift+PageUp / mouse-wheel scrollback works as normal.
///
/// Footer layout (always at bottom):
///   ────────────────────  ← separator
///   HP / MP / room info   ← status bar
///   > typed input         ← input line  ← cursor lives here
///
/// The cursor is always on the input line between calls. `println()` erases
/// the footer, emits text with `\r\n`, then redraws the footer below it.
pub struct Tui {
    input_buf: String,
    term_cols: u16,
    status: String,
    /// Past commands, oldest-first. Up/Down arrow navigates through this.
    history: Vec<String>,
    /// Index into `history` currently being previewed, or `None` when the user
    /// is typing a new command (not browsing history).
    history_pos: Option<usize>,
}

impl Tui {
    /// Enable raw mode, clear screen, draw initial footer.
    pub fn start() -> Self {
        terminal::enable_raw_mode().unwrap();
        let (cols, rows) = terminal::size().unwrap_or((80, 24));
        let mut stdout = io::stdout();
        // Clear and position cursor at separator row so footer renders at bottom.
        execute!(
            stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, rows.saturating_sub(3)),
            cursor::Show,
        )
        .unwrap();
        let tui = Tui {
            input_buf: String::new(),
            term_cols: cols,
            status: String::new(),
            history: Vec::new(),
            history_pos: None,
        };
        let mut stdout = io::stdout();
        tui.draw_footer_queued(&mut stdout);
        stdout.flush().unwrap();
        tui
    }

    /// Append `msg` to the scrollable log and refresh the footer below it.
    pub fn println(&mut self, msg: &str) {
        let mut stdout = io::stdout();
        self.erase_footer_queued(&mut stdout);
        if msg.is_empty() {
            queue!(stdout, Print("\r\n")).unwrap();
        } else {
            for line in msg.lines() {
                queue!(stdout, Print(format!("{}\r\n", line))).unwrap();
            }
        }
        self.draw_footer_queued(&mut stdout);
        stdout.flush().unwrap();
    }

    /// Update the status bar and refresh the footer (no new log line).
    pub fn set_status(&mut self, status: &str) {
        self.status = status.to_string();
        let mut stdout = io::stdout();
        self.erase_footer_queued(&mut stdout);
        self.draw_footer_queued(&mut stdout);
        stdout.flush().unwrap();
    }

    /// Blocking readline in raw mode. Characters are echoed in the input
    /// area; Enter returns the line and echoes it into the scrollable log.
    pub fn read_line(&mut self) -> String {
        self.input_buf.clear();
        self.history_pos = None;
        self.refresh_input();
        loop {
            if event::poll(Duration::from_millis(100)).unwrap_or(false) {
                if let Ok(Event::Key(KeyEvent {
                    code, modifiers, kind: KeyEventKind::Press, ..
                })) = event::read()
                {
                    match code {
                        KeyCode::Enter => {
                            let line = self.input_buf.trim_end().to_string();
                            self.input_buf.clear();
                            self.history_pos = None;
                            if !line.is_empty() {
                                // Avoid consecutive duplicate entries.
                                if self.history.last().map(|l| l != &line).unwrap_or(true) {
                                    self.history.push(line.clone());
                                }
                                let echo = format!("  {} {}", ">".dimmed(), line.dimmed());
                                self.println(&echo);
                            } else {
                                self.refresh_input();
                            }
                            return line;
                        }
                        KeyCode::Up => {
                            if !self.history.is_empty() {
                                let new_pos = match self.history_pos {
                                    None    => self.history.len() - 1,
                                    Some(0) => 0,
                                    Some(i) => i - 1,
                                };
                                self.history_pos = Some(new_pos);
                                self.input_buf = self.history[new_pos].clone();
                                self.refresh_input();
                            }
                        }
                        KeyCode::Down => {
                            match self.history_pos {
                                None => {}  // already at the new-command line
                                Some(i) if i + 1 >= self.history.len() => {
                                    // Past the end of history — return to blank input.
                                    self.history_pos = None;
                                    self.input_buf.clear();
                                    self.refresh_input();
                                }
                                Some(i) => {
                                    self.history_pos = Some(i + 1);
                                    self.input_buf = self.history[i + 1].clone();
                                    self.refresh_input();
                                }
                            }
                        }
                        KeyCode::Backspace => {
                            self.input_buf.pop();
                            self.history_pos = None;
                            self.refresh_input();
                        }
                        KeyCode::Char(c) => {
                            if modifiers.contains(KeyModifiers::CONTROL) && c == 'c' {
                                std::process::exit(0);
                            }
                            self.input_buf.push(c);
                            self.history_pos = None;
                            self.refresh_input();
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Used by combat's real-time input thread to preview typed characters
    /// in the input area without echoing them to the log.
    pub fn set_input_preview(&mut self, preview: &str) {
        self.input_buf = preview.to_string();
        self.refresh_input();
    }

    // ── Rendering ─────────────────────────────────────────────────────────────

    /// Erase the 3-line footer. Cursor must be on the input line when called;
    /// cursor ends on the separator line (col 0) ready for new content.
    fn erase_footer_queued(&self, stdout: &mut io::Stdout) {
        queue!(
            stdout,
            cursor::MoveToColumn(0),
            terminal::Clear(ClearType::CurrentLine), // input line
            cursor::MoveUp(1),
            terminal::Clear(ClearType::CurrentLine), // status line
            cursor::MoveUp(1),
            terminal::Clear(ClearType::CurrentLine), // separator line
        )
        .unwrap();
    }

    /// Draw the 3-line footer. Cursor must be on the separator line (col 0);
    /// cursor ends at the end of the input text on the input line.
    fn draw_footer_queued(&self, stdout: &mut io::Stdout) {
        let sep = "─".repeat(self.term_cols as usize);
        let input_display = format!("  {} {}", ">".bold(), self.input_buf);
        queue!(
            stdout,
            cursor::MoveToColumn(0),
            Print(format!("{}\r\n", sep.dimmed())),
            Print(format!("{}\r\n", self.status)),
            Print(&input_display),
        )
        .unwrap();
    }

    /// Redraw only the input line (used during character-by-character echoing).
    /// Cursor must already be on the input line.
    fn refresh_input(&self) {
        let mut stdout = io::stdout();
        let input_display = format!("  {} {}", ">".bold(), self.input_buf);
        queue!(
            stdout,
            cursor::MoveToColumn(0),
            terminal::Clear(ClearType::CurrentLine),
            Print(&input_display),
        )
        .unwrap();
        stdout.flush().unwrap();
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        // Print a couple of newlines so the shell prompt appears below game output.
        let mut stdout = io::stdout();
        let _ = queue!(stdout, cursor::MoveToColumn(0), Print("\r\n\r\n"));
        let _ = execute!(stdout, cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

use std::io::{self, Stdout};

use crossterm::{
    style::{SetForegroundColor, Color},
    terminal, cursor, ExecutableCommand,
};

pub fn setup_terminal(mut stdout: &Stdout) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;
    Ok(())
}

pub fn setup_styles(mut stdout: &Stdout) -> io::Result<()> {
    stdout.execute(SetForegroundColor(Color::White))?;
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;
    Ok(())
}

pub struct CleanUp;

#[allow(dead_code)]
impl CleanUp {
    pub fn new() -> Self {
        Self
    }
}

/*impl Drop for CleanUp {
    fn drop(&mut self) {
        let mut stdout = io::stdout();
        stdout.execute(cursor::Show).expect("Failed to show cursor.");
        stdout.execute(terminal::LeaveAlternateScreen).expect("Failed to leave alternate screen.");
        terminal::disable_raw_mode().expect("Failed to disable raw mode.");
    }
}*/

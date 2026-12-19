use crate::app::App;

use std::io::{self, Stdout, Write};

use crossterm::{
    style::{self, Color, Stylize},
    cursor, terminal, QueueableCommand,
};

use colors::*;

pub mod colors {
    use crossterm::style::Color;

    pub const DEFAULT_LETTER_COLOR: Color = Color::Green;
    pub const DEBUG_COLOR:          Color = Color::Rgb { r: 255, g: 255, b: 255 };
}

fn screen_bounded_move(mut stdout: &Stdout, x: u16, y: u16) -> io::Result<bool> {
    let size = terminal::size()?;
    if x < size.0 && y < size.1 {
        stdout.queue(cursor::MoveTo(x, y))?;
        return Ok(true);
    }
    Ok(false)
}

fn draw_text(mut stdout: &Stdout, text: String, x: u16, y: u16, color: Color) -> io::Result<()> {
    screen_bounded_move(stdout, x, y)?;
    stdout.queue(style::Print(text.with(color)))?;
    Ok(())
}

pub fn draw_screen(mut stdout: &Stdout, app: &mut App) -> io::Result<()> {
    let size = terminal::size()?;

    if !app.state.paused {
        app.step_trails(stdout)?;
    }

    if App::DEBUG {
        draw_text(stdout, format!("FPS: {:.2}", app.get_fps()), 2, 1, DEBUG_COLOR)?;
        draw_text(stdout, format!("(size.0, size.1): ({}, {})", size.0, size.1), 2, 3, DEBUG_COLOR)?;
        draw_text(stdout, format!("trails.len(): {}", app.trails.len()), 2, 4, DEBUG_COLOR)?;
    }

    stdout.flush()?;
    Ok(())
}

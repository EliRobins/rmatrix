use crate::app::App;

use std::io::{self, Stdout, Write};

use crossterm::terminal;

pub mod colors {
    use crossterm::style::Color;

    pub const DEFAULT_LETTER_COLOR: Color = Color::Green;
    pub const GREY_LETTER_COLOR:    Color = Color::Grey;
    pub const DEBUG_COLOR:          Color = Color::White;
}

use colors::*;

pub fn draw_screen(mut stdout: &Stdout, app: &mut App) -> io::Result<()> {
    let size = terminal::size()?;

    if !app.state.paused {
        app.step_trails(stdout)?;
    }

    if app.state.show_debug {
        app.debug_text = Vec::new();
        app.debug_text.push((format!("TPS: {:.2}", f64::min(app.get_tps(), 99.99)), 2, 1, DEBUG_COLOR));
        if App::DEBUG {
            app.debug_text.push((format!("dimensions: ({}, {})", size.0, size.1), 2, 2, DEBUG_COLOR));
            app.debug_text.push((format!("rainbow: {}", app.state.rainbow), 2, 3, DEBUG_COLOR));
            app.debug_text.push((format!("paused: {}", app.state.paused), 2, 4, DEBUG_COLOR));
        }
        app.draw_debug(stdout)?;
    }

    stdout.flush()?;
    Ok(())
}

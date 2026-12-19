mod setup;
mod ui;
mod app;

use crate::{
    setup::{setup_terminal, setup_styles, CleanUp},
    ui::draw_screen,
    app::{process_keypress, App},
};

use std::{
    time::Duration,
    io,
};

use crossterm::{
    event::{self, poll, Event},
    terminal,
};

const POLL_RATE: Duration = Duration::from_millis(16);
const INITIAL_TPS: f64 = 20.0;

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    setup_terminal(&stdout)?;
    setup_styles(&stdout)?;
    let clean_up = CleanUp::new();

    let size = terminal::size()?;
    
    let mut app = App::new(size.0, INITIAL_TPS);

    loop {
        if poll(POLL_RATE)? {
            let event = event::read()?;
            
            match event {
                Event::Key(key_event) => {
                    let should_quit = process_keypress(key_event.code, &stdout, &mut app)?;
                    if should_quit { break; }
                },
                Event::Resize(width, height) => {
                    app.resize(&stdout, width, height)?;
                },
                _ => {},
            }
        }

        if app.tick() {
            draw_screen(&stdout, &mut app)?;
        }
    }

    drop(clean_up);
    Ok(())
}

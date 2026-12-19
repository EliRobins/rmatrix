use crossterm::event::KeyCode;

use std::io::{self, Stdout};

use timer::{Timer, tps_to_tick_length};

use crossterm::{
    style::{self, Stylize, Color},
    cursor, terminal, QueueableCommand,
};

use crate::ui::colors::DEFAULT_LETTER_COLOR;

pub fn process_keypress(key_code: KeyCode, app: &mut App) -> bool {
    let mut should_quit = false;

    match key_code {
        KeyCode::Char('q') | KeyCode::Esc => should_quit = true,
        KeyCode::Char('p') => app.state.paused = !app.state.paused,
        KeyCode::Char('r') => app.state.rainbow = !app.state.rainbow,
        _ => {},
    }

    should_quit
}

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct State {
    pub paused: bool,
    pub rainbow: bool,
}

pub struct App {
    pub trails: Vec<Vec<(usize, usize)>>,
    pub timer: Timer,
    pub state: State,
}

fn screen_bounded_move(mut stdout: &Stdout, x: u16, y: u16) -> io::Result<bool> {
    let size = terminal::size()?;
    if x < size.0 && y < size.1 {
        stdout.queue(cursor::MoveTo(x, y))?;
        return Ok(true);
    }
    Ok(false)
}

fn init_trails(width: u16) -> Vec<Vec<(usize, usize)>> {
    let mut trails = Vec::new();
    trails.resize_with(width as usize, || Vec::new());
    trails
}

fn rand_char(min: u8, max: u8) -> char {
    (min + (rand::random::<f64>() * (max - min) as f64) as u8) as char
}

fn write_char(mut stdout: &Stdout, ch: char, x: usize, y: usize, color: Color) -> io::Result<()> {
    screen_bounded_move(stdout, x as u16, y as u16)?;
    stdout.queue(style::Print(ch.with(color)))?;
    Ok(())
}

#[allow(dead_code)]
fn write_str(mut stdout: &Stdout, s: &str, x: usize, y: usize) -> io::Result<()> {
    screen_bounded_move(stdout, x as u16, y as u16)?;
    stdout.queue(style::Print(s.with(DEFAULT_LETTER_COLOR)))?;
    Ok(())
}

fn write_random_char(stdout: &Stdout, x: usize, y: usize, rainbow: bool) -> io::Result<()> {
    let ch = rand_char(33, 127) as char;
    let color = match rainbow {
        true => {
            Color::Rgb {
                r: rand::random::<u8>(),
                g: rand::random::<u8>(),
                b: rand::random::<u8>(),
            }
        },
        false => DEFAULT_LETTER_COLOR
    };
    write_char(stdout, ch, x, y, color)
}

fn write_blank(stdout: &Stdout, x: usize, y: usize) -> io::Result<()> {
    write_char(stdout, ' ', x, y, DEFAULT_LETTER_COLOR)
}

fn increment_start(stdout: &Stdout, col_trails: &mut Vec<(usize, usize)>, x: usize, i: usize) -> io::Result<()> {
    write_blank(stdout, x, col_trails[i].0)?;
    col_trails[i].0 += 1;
    Ok(())
}

fn increment_end(stdout: &Stdout, col_trails: &mut Vec<(usize, usize)>, x: usize, i: usize, rainbow: bool) -> io::Result<()> {
    col_trails[i].1 += 1;
    write_random_char(stdout, x, col_trails[i].1, rainbow)?;
    Ok(())
}

impl App {
    const MAX_TRAILS: usize = 2;
    const TRAIL_PROBABILITY_START: f64 = 0.05;
    const TRAIL_PROBABILITY_END:   f64 = 0.1;
    pub const DEBUG: bool = false;

    pub fn new(width: u16, tps: f64) -> Self {
        Self {
            trails: init_trails(width),
            timer: Timer::new(Some(tps_to_tick_length(tps))),
            state: State::default(),
        }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        let trails = &mut self.trails;
        let (width, height) = (width as usize, height as usize);
        let current_width = trails.len();

        if width < current_width {
            for _ in width + 1 .. current_width {
                trails.pop();
            }
        } else if width > current_width {
            for _ in current_width .. width {
                trails.push(Vec::new());
            }
        }

        for x in 0..width {
            for i in (0..trails[x].len()).rev() {
                if trails[x][i].1 + 1 > height {
                    trails[x][i].1 = height - 1
                }
                if trails[x][i].0 + 1 > height {
                    trails[x].remove(i);
                }
            }
        }
    }

    pub fn tick(&mut self) -> bool {
        if self.timer.try_get_tick() {
            self.timer.send_tick();
            return true;
        }
        false
    }

    #[allow(dead_code)]
    pub fn set_fps(&mut self, tick_length: f64) {
        self.timer.set_tps(tick_length);
    }

    #[allow(dead_code)]
    pub fn get_fps(&self) -> f64 {
        self.timer.get_tps()
    }

    pub fn step_trails(&mut self, stdout: &Stdout) -> io::Result<()> {
        let trails = &mut self.trails;
        let rainbow = self.state.rainbow;
        let size = terminal::size()?;
        let (width, height) = (size.0 as usize, size.1 as usize);

        for x in 0..width {
            let col_trails_len = trails[x].len();
            let col_trails = &mut trails[x];
            if col_trails_len == 0 {
                if rand::random::<f64>() < Self::TRAIL_PROBABILITY_START  && Self::MAX_TRAILS != 0 {
                    col_trails.push((0, 0));
                    write_random_char(stdout, x, 0, rainbow)?;
                }
            } else {
                let i = col_trails_len - 1;
                if col_trails[i].0 == 0 {
                    if rand::random::<f64>() < Self::TRAIL_PROBABILITY_END {
                        increment_start(stdout, col_trails, x, i)?;
                    }
                    if col_trails[i].1 + 1 < height {
                        increment_end(stdout, col_trails, x, i, rainbow)?;
                    }
                } else {
                    if col_trails[i].0 + 1 < height {
                        increment_start(stdout, col_trails, x, i)?;
                        if col_trails[i].1 + 1 < height {
                            increment_end(stdout, col_trails, x, i, rainbow)?;
                        }
                    } else {
                        write_blank(stdout, x, col_trails[i].0)?;
                        col_trails.remove(i);
                    }

                    if rand::random::<f64>() < Self::TRAIL_PROBABILITY_START  && col_trails_len < Self::MAX_TRAILS {
                        col_trails.push((0, 0));
                        write_random_char(stdout, x, 0, rainbow)?;
                    }

                }

                for i in (0 .. col_trails_len - 1).rev() {
                    if col_trails[i].0 + 1 < height {
                        increment_start(stdout, col_trails, x, i)?;
                        if col_trails[i].1 + 1 < height {
                            col_trails[i].1 += 1;
                            write_random_char(stdout, x, col_trails[i].1, rainbow)?;
                        }
                    } else {
                        write_blank(stdout, x, col_trails[i].0)?;
                        col_trails.remove(i);
                    }
                }
            }
        }

        Ok(())
    }
}

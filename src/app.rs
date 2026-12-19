use crossterm::event::KeyCode;

use std::io::{self, Stdout};

use timer::{Timer, tps_to_tick_length};

use crossterm::{
    style::{self, Stylize, Color},
    cursor, terminal, QueueableCommand,
};

use crate::ui::colors;

pub fn process_keypress(key_code: KeyCode, stdout: &Stdout, app: &mut App) -> io::Result<bool> {
    let mut should_quit = false;
    const TPS_INCREMENT: f64 = 5.0;

    match key_code {
        KeyCode::Char('q') | KeyCode::Esc => should_quit = true,
        KeyCode::Char('p') => {
            if app.state.show_debug {
                app.erase_debug(stdout)?;
            }
            app.state.paused = !app.state.paused;
        },
        KeyCode::Char('r') => {
            if app.state.show_debug {
                app.erase_debug(stdout)?;
            }
            app.state.rainbow = !app.state.rainbow;
        },
        KeyCode::Char('[') => {
            let new_target_tps = f64::max(app.timer.get_target_tps() - TPS_INCREMENT, 5.0);
            app.set_tps(new_target_tps);
        },
        KeyCode::Char(']') => {
            let new_target_tps = f64::min(app.timer.get_target_tps() + TPS_INCREMENT, 60.0);
            app.set_tps(new_target_tps);
        },
        KeyCode::Char('f') => {
            app.state.show_debug = !app.state.show_debug;
            if !app.state.show_debug {
                app.erase_debug(stdout)?;
                app.debug_text = Vec::new();
            }
        },
        _ => {},
    }

    Ok(should_quit)
}

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct State {
    pub paused: bool,
    pub rainbow: bool,
    pub show_debug: bool,
}

pub struct App {
    pub trails: Vec<Vec<(usize, usize)>>,
    pub buffer: Vec<(char, usize, usize, Color)>,
    pub debug_text: Vec<(String, usize, usize, Color)>,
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

fn rand_u8(min: u8, max: u8) -> u8 {
    min + (rand::random::<f64>() * (max - min) as f64) as u8
}

fn rand_char(min: u8, max: u8) -> char {
    rand_u8(min, max) as char
}

fn rand_color(min: (u8, u8, u8), max: (u8, u8, u8)) -> Color {
    Color::Rgb {
        r: rand_u8(min.0, max.0),
        g: rand_u8(min.1, max.1),
        b: rand_u8(min.2, max.2),
    }
}

fn write_char(mut stdout: &Stdout, ch: char, x: usize, y: usize, color: Color) -> io::Result<()> {
    screen_bounded_move(stdout, x as u16, y as u16)?;
    stdout.queue(style::Print(ch.with(color)))?;
    Ok(())
}

fn write_random_char(stdout: &Stdout, x: usize, y: usize, buffer: &mut Vec<(char, usize, usize, Color)>, rainbow: bool) -> io::Result<()> {
    let ch = rand_char(33, 127) as char;
    let color = match rainbow {
        true => rand_color((100, 100, 100), (200, 200, 200)),
        false => colors::DEFAULT_LETTER_COLOR
    };
    buffer.push((ch, x, y, color));
    write_char(stdout, ch, x, y, colors::GREY_LETTER_COLOR)
}

fn write_blank(stdout: &Stdout, x: usize, y: usize) -> io::Result<()> {
    write_char(stdout, ' ', x, y, colors::DEFAULT_LETTER_COLOR)
}

fn increment_start(stdout: &Stdout, col_trails: &mut Vec<(usize, usize)>, x: usize, i: usize) -> io::Result<()> {
    write_blank(stdout, x, col_trails[i].0)?;
    col_trails[i].0 += 1;
    Ok(())
}

fn increment_end(stdout: &Stdout, col_trails: &mut Vec<(usize, usize)>, x: usize, i: usize, buffer: &mut Vec<(char, usize, usize, Color)>, rainbow: bool) -> io::Result<()> {
    col_trails[i].1 += 1;
    write_random_char(stdout, x, col_trails[i].1, buffer, rainbow)?;
    Ok(())
}

fn draw_text(mut stdout: &Stdout, text: String, x: u16, y: u16, color: Color) -> io::Result<()> {
    screen_bounded_move(stdout, x, y)?;
    stdout.queue(style::Print(text.with(color)))?;
    Ok(())
}

impl App {
    const MAX_TRAILS: usize = 4;
    const MIN_TRAIL_HEIGHT: usize = 12;
    const MAX_TRAIL_HEIGHT: usize = 23;
    const TRAIL_PROBABILITY_START: f64 = 0.05;
    const TRAIL_PROBABILITY_END:   f64 = 0.1;
    pub const DEBUG: bool = false;

    pub fn new(width: u16, tps: f64) -> Self {
        Self {
            trails: init_trails(width),
            buffer: Vec::new(),
            debug_text: Vec::new(),
            timer: Timer::new(Some(tps_to_tick_length(tps))),
            state: State::default(),
        }
    }

    pub fn draw_debug(&self, stdout: &Stdout) -> io::Result<()> {
        for (s, x, y, color) in self.debug_text.clone() {
            draw_text(stdout, s, x as u16, y as u16, color)?;
        }

        Ok(())
    }

    pub fn erase_debug(&self, stdout: &Stdout) -> io::Result<()> {
        use std::iter;

        for (s, x, y, color) in self.debug_text.clone() {
            draw_text(stdout, iter::repeat(' ').take(s.len()).collect::<String>(), x as u16, y as u16, color)?;
        }

        Ok(())
    }

    pub fn resize(&mut self, stdout: &Stdout, width: u16, height: u16) -> io::Result<()> {
        let trails = &mut self.trails;
        let buffer = &mut self.buffer;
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

        for i in (0..buffer.len()).rev() {
            if buffer[i].1 + 1 > width || buffer[i].2 + 1 > height {
                buffer.remove(i);
            }
        }

        if self.state.show_debug {
            self.erase_debug(stdout)?;
        }

        Ok(())
    }

    pub fn tick(&mut self) -> bool {
        if self.timer.try_get_tick() {
            self.timer.send_tick();
            return true;
        }
        false
    }

    pub fn set_tps(&mut self, tick_length: f64) {
        self.timer.set_tps(tick_length);
    }

    pub fn get_tps(&self) -> f64 {
        self.timer.get_tps()
    }

    pub fn step_trails(&mut self, stdout: &Stdout) -> io::Result<()> {
        self.step_buffer(stdout)?;

        let trails = &mut self.trails;
        let buffer = &mut self.buffer;
        let rainbow = self.state.rainbow;
        let size = terminal::size()?;
        let (width, height) = (size.0 as usize, size.1 as usize);

        for x in (0..width).filter(|x| x % 2 == 0) {
            let col_trails_len = trails[x].len();
            let col_trails = &mut trails[x];
            if col_trails_len == 0 {
                if rand::random::<f64>() < Self::TRAIL_PROBABILITY_START  && Self::MAX_TRAILS != 0 {
                    col_trails.push((0, 0));
                    write_random_char(stdout, x, 0, buffer, rainbow)?;
                }
            } else {
                let i = col_trails_len - 1;
                if col_trails[i].0 == 0 {
                    if (rand::random::<f64>() < Self::TRAIL_PROBABILITY_END && Self::MIN_TRAIL_HEIGHT < col_trails[i].1 + 1) || (col_trails[i].1 + 1 >= Self::MAX_TRAIL_HEIGHT || col_trails[i].1 + 1 >= height) {
                        increment_start(stdout, col_trails, x, i)?;
                    }
                    if col_trails[i].1 + 1 < height {
                        increment_end(stdout, col_trails, x, i, buffer, rainbow)?;
                    }
                } else {
                    if col_trails[i].0 + 1 < height {
                        increment_start(stdout, col_trails, x, i)?;
                        if col_trails[i].1 + 1 < height {
                            increment_end(stdout, col_trails, x, i, buffer, rainbow)?;
                        }
                    } else {
                        write_blank(stdout, x, col_trails[i].0)?;
                        col_trails.remove(i);
                    }

                    if rand::random::<f64>() < Self::TRAIL_PROBABILITY_START  && col_trails_len < Self::MAX_TRAILS {
                        col_trails.push((0, 0));
                        write_random_char(stdout, x, 0, buffer, rainbow)?;
                    }

                }

                for i in (0 .. col_trails_len - 1).rev() {
                    if col_trails[i].0 + 1 < height {
                        increment_start(stdout, col_trails, x, i)?;
                        if col_trails[i].1 + 1 < height {
                            col_trails[i].1 += 1;
                            write_random_char(stdout, x, col_trails[i].1, buffer, rainbow)?;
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

    pub fn step_buffer(&mut self, stdout: &Stdout) -> io::Result<()> {
        let buffer = &mut self.buffer;

        for i in (0..buffer.len()).rev() {
            write_char(stdout, buffer[i].0, buffer[i].1, buffer[i].2, buffer[i].3)?;
            buffer.remove(i);
        }

        Ok(())
    }
}

// devela/examples/sys/os/term/pet.rs
//
//! Runs your shell with a pet walking over it.
//!
//! The shell runs in a pseudoterminal (`LinuxPty`), and what it prints is parsed
//! (`TermOutputParser`) and applied to a virtual screen (`TermScreen`). Each frame is
//! that screen with the pet drawn on top, so the pet never disturbs what's under it.
//!
//! The pet walks while you type, and falls asleep when nothing happens for a while.
//!
//! Exit the shell to finish. Give it a command to run that instead of the shell.
//!
//! Run with: `cargo run --example term_pet -F std,linux,process,term,time,grapheme`
//
// TOC
// - main
// - View
// - Pet

use ::core::ops::Range;
use devela::{CString, Duration, Env, Error, Fs, GraphemeU8, SystemInstant, ext, is, pos};
use devela::{Linux, LinuxArgs, LinuxPollFd, LinuxPty};
use devela::{TermColor, TermPen, TermStyle, TextelWidthMode};
use devela::{TermGrid, TermLinux, TermMode, TermRenderer, TermSize};
use devela::{TermOutput, TermOutputParser, TermScreen, TermScreenCell, TermScreenMode};

/// Each cell holds a grapheme cluster of up to 13 bytes, taking 24 in total.
type Text = GraphemeU8<13>;
type Cell = TermScreenCell<Text>;

/// The time between the steps of the pet.
const TICK: Duration = Duration::from_millis(125);

fn main() -> Result<(), Box<dyn Error>> {
    let mut size = Linux::terminal_size()?;
    let mut pty = LinuxPty::open(size)?;

    // Run the shell, or a command with it, with the same environment but for the terminal.
    // For a command the shell is interactive too, to have the user's aliases and paths.
    let shell = CString::new(Env::var("SHELL").unwrap_or("/bin/sh".into()))?;
    let mut command = Env::args().nth(1).unwrap_or_default();
    for arg in Env::args().skip(2) {
        command += &format!(" '{}'", arg.replace('\'', r"'\''")); // keeps each argument whole
    }
    let command = CString::new(command)?;
    let mut args = LinuxArgs::<4>::from_slice(&[&shell])?;
    if !command.is_empty() {
        args.push(c"-i")?;
        args.push(c"-c")?;
        args.push(&command)?;
    }
    let environ = Fs::read("/proc/self/environ")?;
    let mut vars = LinuxArgs::<1024>::new();
    vars.push_block_truncate(&environ);
    vars.set_var(c"TERM=xterm-256color")?;
    vars.set_var(c"COLORTERM=truecolor")?;
    let mut child = pty.spawn(&shell, &args, &vars)?;

    let mut term = TermLinux::open()?;
    let session = term.session(TermMode::raw().fullscreen())?;
    let mut view = View::new(size)?;
    let mut parser = TermOutputParser::<1024>::new();
    let mut pet = Pet::default();
    let mut next_tick = SystemInstant::now() + TICK;
    let mut can_write = true;
    let mut buf = [0; 16 * 1024];

    loop {
        // Wait for what the user types, for what the program prints, or for the next step.
        // After writing to the program, don't read more input until it can take it.
        let (input, output) = if can_write { (0, 0) } else { (-1, LinuxPollFd::OUT) };
        let mut fds = [
            LinuxPollFd::new(input, LinuxPollFd::IN),
            LinuxPollFd::new(pty.as_raw(), LinuxPollFd::IN | output),
        ];
        let wait = next_tick.saturating_duration_since(SystemInstant::now());
        Linux::poll_fds(&mut fds, Some(wait))?;

        can_write |= fds[1].returned(LinuxPollFd::OUT);
        if fds[0].returned(LinuxPollFd::IN) {
            let n = Linux::read_fd(0, &mut buf[..256])?;
            pty.write_all_raw(&buf[..n])?;
            can_write = false;
            pet.awake(16);
        }
        if fds[1].returned(LinuxPollFd::IN | LinuxPollFd::HUP) {
            let n = pty.read_raw(&mut buf)?;
            is! { n == 0, break } // the program has finished
            let mut bytes = &buf[..n];
            while let Some(output) = parser.parse_next(&mut bytes) {
                match output {
                    // Let the outer terminal ring, and show the title.
                    TermOutput::Control(7) => term.print(b"\x07")?,
                    TermOutput::Osc(osc) if osc.starts_with(b"0;") || osc.starts_with(b"2;") => {
                        term.print(&[b"\x1b]", osc, b"\x07"].concat())?;
                    }
                    _ => view.screen.apply(output),
                }
            }
            pty.write_all_raw(view.screen.replies())?;
            view.screen.clear_replies();
            pet.awake(0);
        }

        if SystemInstant::now() >= next_tick {
            next_tick = SystemInstant::now() + TICK;
            let new_size = Linux::terminal_size()?;
            if new_size != size {
                size = new_size;
                view.resize(size)?;
                pty.set_size(size)?;
            }
            pet.step(&view.screen);
        } else if view.screen.modes().has_sync_update() {
            continue; // the program hasn't finished drawing
        }
        term.print(view.draw(&pet)?)?;
    }
    term.print(view.finish()?)?;
    drop(session);

    let status = child.wait()?;
    match (status.exit_code(), status.kill_signal()) {
        (Some(code), _) => println!("The program finished with code {code}."),
        (_, signal) => println!("The program was killed by {signal:?}."),
    }
    Ok(())
}

/// The screen of the program, and how it's shown in the outer terminal.
struct View {
    screen: TermScreen<Text, Vec<Cell>>,
    /// The last frame shown: the screen, with the pet on top.
    frame: TermGrid<Cell, Vec<Cell>>,
    render: TermRenderer<Vec<u8>>,
    /// The state of the outer terminal.
    modes: TermScreenMode,
    shape: u8,
    /// The rows where the pet was.
    pet_rows: Range<usize>,
}
impl View {
    fn new(size: TermSize) -> Result<Self, Box<dyn Error>> {
        let extent = ext!(size.cols as usize, size.rows as usize);
        let screen = TermScreen::with_size(extent)?;
        Ok(Self {
            frame: screen.grid().clone(),
            screen,
            render: Self::renderer(size),
            modes: TermScreenMode::DEFAULT,
            shape: 0,
            pet_rows: 0..0,
        })
    }
    /// Returns a renderer with enough space for a frame where every cell has its own colors.
    fn renderer(size: TermSize) -> TermRenderer<Vec<u8>> {
        let cells = size.cols as usize * size.rows as usize;
        TermRenderer::with_buf_len(size.cols, size.rows, 1024 + cells * 80)
    }
    fn resize(&mut self, size: TermSize) -> Result<(), Box<dyn Error>> {
        self.screen.resize_grow(ext!(size.cols as usize, size.rows as usize))?;
        self.frame = self.screen.grid().clone();
        self.render = Self::renderer(size);
        Ok(())
    }

    /// Returns the bytes that update the outer terminal.
    fn draw(&mut self, pet: &Pet) -> Result<&[u8], Box<dyn Error>> {
        // Only the rows that have changed, and the ones where the pet was, or is now.
        let pet_rows = pet.rows(&self.screen);
        let mut rows = self.screen.take_damage();
        for other in [&self.pet_rows, &pet_rows] {
            if rows.is_empty() {
                rows = other.clone();
            } else if !other.is_empty() {
                rows = rows.start.min(other.start)..rows.end.max(other.end);
            }
        }
        let grid = self.screen.grid();
        self.frame.blit_at(&grid.view_rows(rows.clone()), pos!(0, rows.start));
        pet.draw(&mut self.frame, &pet_rows);
        self.pet_rows = pet_rows;

        let (render, modes) = (&mut self.render, self.screen.modes());
        render.clear_buffer();
        render.try_push_str("\x1b[?2026h\x1b[?25l")?;
        render.try_render_grid_at(&self.frame.view_rows(rows.clone()), 0, rows.start as u16)?;
        // The outer terminal encodes the input the way the program asks for.
        render.try_screen_modes(self.modes, modes)?;
        self.modes = modes;
        if self.shape != self.screen.cursor_shape() {
            self.shape = self.screen.cursor_shape();
            render.try_push_str(&format!("\x1b[{} q", self.shape))?;
        }
        let [x, y] = self.screen.cursor().dim;
        render.try_cursor_move_to0(x as u16, y as u16)?;
        is! { modes.has_cursor_visible(), render.try_cursor_show()?; }
        render.try_push_str("\x1b[?2026l")?;
        Ok(render.buffered())
    }
    /// Returns the bytes that leave the outer terminal as it was.
    fn finish(&mut self) -> Result<&[u8], Box<dyn Error>> {
        self.render.clear_buffer();
        self.render.try_screen_modes(self.modes, TermScreenMode::DEFAULT)?;
        self.render.try_push_str("\x1b[0 q")?;
        Ok(self.render.buffered())
    }
}

/// A small cuadruped that walks and sleeps.
#[derive(Default)]
struct Pet {
    x: usize,
    left: bool,
    /// The number of steps given.
    steps: usize,
    /// How many steps it has been idle for.
    idle: usize,
    /// How many steps it will keep running for.
    run: usize,
}
impl Pet {
    const WIDTH: usize = 9;
    const HEIGHT: usize = 3;
    /// The steps without activity until it falls asleep.
    const SLEEPY: usize = 80;

    fn awake(&mut self, run: usize) {
        self.idle = 0;
        self.run = self.run.max(run);
    }
    fn is_asleep(&self) -> bool {
        self.idle >= Self::SLEEPY
    }
    fn step(&mut self, screen: &TermScreen<Text, Vec<Cell>>) {
        self.steps += 1;
        self.idle += 1;
        self.run = self.run.saturating_sub(1);
        // It walks a cell every two steps, and stops now and then.
        let pause = self.steps / 24 % 4 == 3;
        is! { self.is_asleep() || (self.run == 0 && (pause || self.steps % 2 == 1)), return }
        let last = screen.grid().width().saturating_sub(Self::WIDTH);
        is! { self.x == 0, self.left = false, is! { self.x >= last, self.left = true } }
        self.x = if self.left { self.x.saturating_sub(1) } else { (self.x + 1).min(last) };
    }

    /// Returns the rows it takes: on top of the cursor's line if it's among the last ones,
    /// or else at the bottom. It hides if there's no space.
    fn rows(&self, screen: &TermScreen<Text, Vec<Cell>>) -> Range<usize> {
        let [_, cursor_y] = screen.cursor().dim;
        let height = screen.grid().height();
        let floor = if cursor_y + Self::HEIGHT >= height { cursor_y } else { height };
        if floor < Self::HEIGHT || screen.grid().width() < Self::WIDTH {
            return 0..0;
        }
        floor - Self::HEIGHT..floor
    }
    fn draw(&self, frame: &mut TermGrid<Cell, Vec<Cell>>, at: &Range<usize>) {
        let blink = self.steps % 30 < 2;
        let mut rows = match (self.is_asleep(), self.x % 2 == 0) {
            (true, _) if self.steps / 8 % 2 == 0 => ["       z ", "         ", " \\_(_-.-)"],
            (true, _) => ["        Z", "      z  ", " \\_(_-.-)"],
            (_, true) => ["     ^ ^ ", " \\__(o.o)", "  /\\ /\\  "],
            (_, false) => ["     ^ ^ ", " /__(o.o)", "  || ||  "],
        }
        .map(String::from);
        is! { blink, rows[1] = rows[1].replace('o', "-") }
        is! { self.left, rows = rows.map(|row| row.chars().rev().map(mirror).collect()) }
        let pen = TermPen::PLAIN.with_style(TermStyle::BOLD).with_fg(TermColor::indexed(214));
        for (y, row) in at.clone().zip(rows) {
            // The spaces are transparent, and so is the background of the rest.
            for (i, c) in row.char_indices().filter(|(_, c)| *c != ' ') {
                let (x, c) = (self.x + i, c.to_string());
                let bg = frame.get_xy(x, y).map_or(TermColor::DEFAULT, |cell| cell.bg());
                frame.write_clusters_xy(x, y, &c, pen.with_bg(bg), TextelWidthMode::Terminal);
            }
        }
    }
}
/// Returns the character that looks like `c` in a mirror.
fn mirror(c: char) -> char {
    match c {
        '/' => '\\',
        '\\' => '/',
        '(' => ')',
        ')' => '(',
        c => c,
    }
}

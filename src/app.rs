use std::io;
use std::time::{Duration, Instant};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::simulation::Simulation;
use crate::ui::render;

const FRAME_RATE_MS: u64 = 50; // ~20 FPS

pub struct App {
    width: usize,
    height: usize,
}

impl App {
    pub fn new(width: usize, height: usize) -> Self {
        App { width, height }
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Build and start simulation
        let sim = Simulation::new(self.width, self.height);
        sim.start();
        let state = sim.state;

        // Main render loop
        let result = (|| {
            loop {
                let frame_start = Instant::now();

                // Draw
                {
                    let s = state.lock().unwrap();
                    terminal.draw(|f| render(f, &s))?;
                }

                // Handle input
                let elapsed = frame_start.elapsed();
                let timeout = Duration::from_millis(FRAME_RATE_MS)
                    .checked_sub(elapsed)
                    .unwrap_or_default();

                if event::poll(timeout)? {
                    if let Event::Key(key) = event::read()? {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => break,
                            KeyCode::Up => {
                                let mut s = state.lock().unwrap();
                                if s.event_log_scroll > 0 {
                                    s.event_log_scroll -= 1;
                                }
                            }
                            KeyCode::Down => {
                                let mut s = state.lock().unwrap();
                                let max_lines = 5; // Panel height - borders
                                let total = s.event_log.len();
                                if s.event_log_scroll < total.saturating_sub(max_lines) {
                                    s.event_log_scroll += 1;
                                }
                            }
                            _ => continue,
                        }
                    }
                }
            }
            Ok::<(), anyhow::Error>(())
        })();

        // Restore terminal
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }
}

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::base::Base;
use crate::map::GameMap;
use crate::messages::Message;
use crate::robots::{Collector, Scout};

const NUM_SCOUTS: usize = 3;
const NUM_COLLECTORS: usize = 3;
const TICK_MS: u64 = 80;

/// Snapshot of robot positions for the UI renderer.
#[derive(Clone)]
pub struct RobotPos {
    pub pos: (usize, usize),
    pub is_collector: bool,
}

/// Shared mutable state between simulation and UI.
pub struct SimState {
    pub map: GameMap,
    pub base: Base,
    pub robot_positions: Vec<RobotPos>,
    pub event_log: Vec<String>,
    pub event_log_scroll: usize,
    pub tick: u64,
}

pub type SharedState = Arc<Mutex<SimState>>;

pub struct Simulation {
    pub state: SharedState,
}

impl Simulation {
    pub fn new(width: usize, height: usize) -> Self {
        let map = GameMap::generate(width, height);
        let base = Base::new(map.base_pos);

        let mut robot_positions = Vec::new();
        for _ in 0..NUM_SCOUTS {
            robot_positions.push(RobotPos {
                pos: map.base_pos,
                is_collector: false,
            });
        }
        for _ in 0..NUM_COLLECTORS {
            robot_positions.push(RobotPos {
                pos: map.base_pos,
                is_collector: true,
            });
        }

        let state = Arc::new(Mutex::new(SimState {
            map,
            base,
            robot_positions,
            event_log: Vec::new(),
            event_log_scroll: 0,
            tick: 0,
        }));

        Simulation { state }
    }

    /// Spawn all robot threads and the message-processing thread.
    pub fn start(&self) {
        let (tx, rx): (Sender<Message>, Receiver<Message>) = mpsc::channel();

        // Spawn scouts
        for i in 0..NUM_SCOUTS {
            let state_clone = Arc::clone(&self.state);
            let tx_clone = tx.clone();
            thread::spawn(move || {
                let (w, h, pos) = {
                    let s = state_clone.lock().unwrap();
                    (s.map.width, s.map.height, s.map.base_pos)
                };
                let mut scout = Scout::new(i, pos, w, h);
                loop {
                    scout.tick(&state_clone, &tx_clone);
                    // Update shared position
                    {
                        let mut s = state_clone.lock().unwrap();
                        s.robot_positions[i].pos = scout.pos;
                    }
                    thread::sleep(Duration::from_millis(TICK_MS));
                }
            });
        }

        // Spawn collectors
        for i in 0..NUM_COLLECTORS {
            let state_clone = Arc::clone(&self.state);
            let tx_clone = tx.clone();
            thread::spawn(move || {
                let (w, h, pos) = {
                    let s = state_clone.lock().unwrap();
                    (s.map.width, s.map.height, s.map.base_pos)
                };
                let mut collector = Collector::new(i, pos, w, h);
                loop {
                    collector.tick(&state_clone, &tx_clone);
                    {
                        let mut s = state_clone.lock().unwrap();
                        s.robot_positions[NUM_SCOUTS + i].pos = collector.pos;
                    }
                    thread::sleep(Duration::from_millis(TICK_MS));
                }
            });
        }

        // Message-processing thread: feeds messages to the base
        let state_clone = Arc::clone(&self.state);
        thread::spawn(move || {
            for msg in rx {
                let log_entry = describe_message(&msg);
                let mut s = state_clone.lock().unwrap();
                s.base.process_message(msg);
                if let Some(entry) = log_entry {
                    s.event_log.push(entry);
                    if s.event_log.len() > 100 {
                        s.event_log.remove(0);
                        if s.event_log_scroll > 0 {
                            s.event_log_scroll = s.event_log_scroll.saturating_sub(1);
                        }
                    }
                }
                s.tick += 1;
            }
        });
    }
}

fn describe_message(msg: &Message) -> Option<String> {
    match msg {
        Message::ResourceDiscovered {
            pos,
            kind,
            quantity,
        } => Some(format!(
            "Nouveau gisement {:?} decouvert en ({}, {}) - {} unite(s)",
            kind, pos.0, pos.1, quantity
        )),
        Message::ObstacleDiscovered { pos } => {
            Some(format!("Obstacle detecte en ({}, {})", pos.0, pos.1))
        }
        Message::ResourceCollected { pos, kind } => Some(format!(
            "1 unite de {:?} recoltee en ({}, {})",
            kind, pos.0, pos.1
        )),
        Message::ResourceDeposited { kind, amount } => Some(format!(
            "{} unite(s) de {:?} deposee(s) a la base",
            amount, kind
        )),
        Message::ResourceDepleted { pos } => {
            Some(format!("Gisement epuise en ({}, {})", pos.0, pos.1))
        }
    }
}

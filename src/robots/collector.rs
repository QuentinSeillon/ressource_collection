use std::sync::mpsc::Sender;

use crate::map::{ResourceKind, Tile};
use crate::messages::Message;
use crate::simulation::SharedState;

#[derive(Debug, Clone, PartialEq)]
enum CollectorState {
    Idle,
    GoingToResource { target: (usize, usize) },
    Collecting { target: (usize, usize) },
    ReturningToBase,
}

pub struct Collector {
    #[allow(dead_code)]
    pub id: usize,
    pub pos: (usize, usize),
    pub known: Vec<Vec<Option<Tile>>>,
    pub carrying: Option<(ResourceKind, u32)>,
    state: CollectorState,
}

impl Collector {
    pub fn new(id: usize, pos: (usize, usize), width: usize, height: usize) -> Self {
        Collector {
            id,
            pos,
            known: vec![vec![None; height]; width],
            carrying: None,
            state: CollectorState::Idle,
        }
    }

    pub fn tick(&mut self, state: &SharedState, tx: &Sender<Message>) {
        let (width, height, base_pos) = {
            let s = state.lock().unwrap();
            (s.map.width, s.map.height, s.map.base_pos)
        };

        self.absorb_knowledge(state);

        match self.state.clone() {
            CollectorState::Idle => {
                // Find a known resource to collect
                if let Some(target) = self.find_resource_target(state) {
                    self.state = CollectorState::GoingToResource { target };
                }
            }

            CollectorState::GoingToResource { target } => {
                if self.pos == target {
                    self.state = CollectorState::Collecting { target };
                } else {
                    let next = crate::robots::pathfinding::next_step_toward(
                        &self.known,
                        self.pos,
                        target,
                        width,
                        height,
                        Some(state),
                    );
                    if let Some(step) = next {
                        self.pos = step;
                    } else {
                        // Can't reach it anymore, go idle
                        self.state = CollectorState::Idle;
                    }
                }
            }

            CollectorState::Collecting { target } => {
                // Collect one unit from the resource
                let mut s = state.lock().unwrap();
                match s.map.get_mut(target.0, target.1) {
                    Tile::Resource { kind, quantity } => {
                        if *quantity == 0 {
                            drop(s);
                            self.known[target.0][target.1] = Some(Tile::Empty);
                            self.state = CollectorState::Idle;
                            return;
                        }

                        let k = *kind;
                        *quantity -= 1;
                        let remaining = *quantity;
                        drop(s);

                        let _ = tx.send(Message::ResourceCollected {
                            pos: target,
                            kind: k,
                        });
                        self.carrying = Some((k, 1));

                        if remaining == 0 {
                            let _ = tx.send(Message::ResourceDepleted { pos: target });
                            // Update local knowledge
                            self.known[target.0][target.1] = Some(Tile::Empty);
                        }
                        self.state = CollectorState::ReturningToBase;
                    }
                    _ => {
                        // Resource gone
                        drop(s);
                        self.known[target.0][target.1] = Some(Tile::Empty);
                        self.state = CollectorState::Idle;
                    }
                }
            }

            CollectorState::ReturningToBase => {
                if self.pos == base_pos {
                    // Deposit resources
                    if let Some((kind, amount)) = self.carrying.take() {
                        let _ = tx.send(Message::ResourceDeposited { kind, amount });
                    }
                    self.state = CollectorState::Idle;
                } else {
                    let next = crate::robots::pathfinding::next_step_toward(
                        &self.known,
                        self.pos,
                        base_pos,
                        width,
                        height,
                        Some(state),
                    );
                    if let Some(step) = next {
                        self.pos = step;
                    }
                }
            }
        }
    }

    /// Find the nearest known resource from shared base knowledge.
    fn find_resource_target(&self, state: &SharedState) -> Option<(usize, usize)> {
        let s = state.lock().unwrap();
        s.base
            .known_resources
            .keys()
            .min_by_key(|pos| {
                let dx = pos.0 as i32 - self.pos.0 as i32;
                let dy = pos.1 as i32 - self.pos.1 as i32;
                dx * dx + dy * dy
            })
            .copied()
    }

    fn absorb_knowledge(&mut self, state: &SharedState) {
        let s = state.lock().unwrap();
        for (pos, tile) in &s.base.known_resources {
            self.known[pos.0][pos.1] = Some(tile.clone());
        }
        for pos in &s.base.known_obstacles {
            self.known[pos.0][pos.1] = Some(Tile::Obstacle);
        }
    }
}

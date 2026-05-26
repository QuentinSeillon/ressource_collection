use crate::map::ResourceKind;

/// Messages exchanged between robots and the base via mpsc channels.
#[derive(Debug, Clone)]
pub enum Message {
    /// A scout discovered a resource at the given position.
    ResourceDiscovered {
        pos: (usize, usize),
        kind: ResourceKind,
        quantity: u32,
    },
    /// A scout discovered an obstacle.
    ObstacleDiscovered { pos: (usize, usize) },
    /// A collector collected one unit from a resource tile.
    ResourceCollected {
        pos: (usize, usize),
        kind: ResourceKind,
    },
    /// A collector deposited resources at the base.
    ResourceDeposited {
        kind: ResourceKind,
        amount: u32,
    },
    /// A resource tile is now empty.
    ResourceDepleted { pos: (usize, usize) },
}

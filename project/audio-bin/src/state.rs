use std::sync::atomic::{AtomicBool, AtomicU32};

pub struct PlayerState {
    pub playing: AtomicBool,
    pub volume: AtomicU32,
    pub speed: AtomicU32,
}

impl PlayerState {
    pub fn new() -> Self {
        Self {
            playing: AtomicBool::new(true),
            volume: AtomicU32::new(1.0f32.to_bits()),
            speed: AtomicU32::new(1.0f32.to_bits()),
        }
    }
}
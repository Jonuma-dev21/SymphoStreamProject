use std::sync::{Arc};
use std::sync::atomic::{AtomicU32, Ordering};
use crate::pipeline::node::AudioNode;

pub struct VolumeNode {
    gain: Arc<AtomicU32>,
    input: Box<dyn AudioNode>,
}

impl VolumeNode {
    pub fn new(gain: f32, input: Box<dyn AudioNode>) -> Self {
        Self {
            gain: Arc::new(AtomicU32::new(gain.to_bits())),
            input,
        }
    }

    pub fn get_handle(&self) -> Arc<AtomicU32> {
        self.gain.clone()
    }
}

impl AudioNode for VolumeNode {
    fn next_sample(&mut self) -> f32 {
        let g = f32::from_bits(self.gain.load(Ordering::Relaxed));
        self.input.next_sample() * g
    }
}
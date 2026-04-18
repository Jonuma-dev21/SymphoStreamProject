use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};


pub fn f32_to_atomic(v: f32) -> u32 {
    v.to_bits()
}

pub fn atomic_to_f32(v: u32) -> f32 {
    f32::from_bits(v)
}

pub struct VolumeNode {
    gain: Arc<AtomicU32>,
}

impl VolumeNode {
    pub fn new(gain: f32) -> Self {
        Self {
            gain: Arc::new(AtomicU32::new(f32_to_atomic(gain))),
        }
    }

    pub fn set_gain(&self, value: f32) {
        self.gain.store(f32_to_atomic(value), Ordering::Relaxed);
    }

    pub fn get_gain(&self) -> f32 {
        atomic_to_f32(self.gain.load(Ordering::Relaxed))
    }

    pub fn get_shared(&self) -> Arc<AtomicU32> {
        self.gain.clone()
    }
}

impl AudioNode for VolumeNode {
    fn process_sample(&mut self, input: f32) -> f32 {
        let gain = atomic_to_f32(self.gain.load(Ordering::Relaxed));
        input * gain
    }
}
use crate::pipeline::node::AudioNode;
use std::sync::{Arc};
use std::sync::atomic::{AtomicU32, Ordering};


pub struct FilterNode {
    cut_off: Arc<AtomicU32>,
    prev: f32,
    input: Box<dyn AudioNode>,
}

impl FilterNode {
    pub fn new(cut_off: f32, input: Box<dyn AudioNode>) -> Self {
        Self {
            cut_off: Arc::new(AtomicU32::new(cut_off.to_bits())),
            prev: 0.0,
            input,
        }
    }

    pub fn get_handle(&self) -> Arc<AtomicU32>{
        self.cut_off.clone()
    }
}

impl AudioNode for FilterNode {
    fn next_sample(&mut self) -> f32 {
        let input = self.input.next_sample();
        let cut_off = f32::from_bits(self.cut_off.load(Ordering::Relaxed));

        let filtered = self.prev + cut_off * (input - self.prev);
        self.prev = filtered;

        filtered
    }
}
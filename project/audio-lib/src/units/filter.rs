use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct FilterNode {
    cut_off: f32,
    prev: f32,
}

impl FilterNode {
    pub fn new(cut_off: f32) -> Self {
        Self {
            cut_off,
            prev: 0.0,
        }
    }
}

impl AudioNode for FilterNode {
    fn process_sample(&mut self, input: f32) -> f32 {
        let filtered = self.prev + self.cut_off * (input - self.prev);
        self.prev = filtered;
        filtered
    }
}
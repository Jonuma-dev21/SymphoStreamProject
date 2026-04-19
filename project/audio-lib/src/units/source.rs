use std::sync::Arc;
use crate::pipeline::node::AudioNode;

pub struct SourceNode {
    samples: Arc<Vec<f32>>,
    index: f32,
}

impl SourceNode {
    pub fn new(samples: Arc<Vec<f32>>) -> Self {
        Self {
            samples,
            index: 0.0,
        }
    }
}

impl AudioNode for SourceNode {
    fn next_sample(&mut self) -> f32 {
        let i = self.index as usize;

        let value = if i < self.samples.len() {
            self.samples[i]
        } else {
            0.0
        };

        self.index += 1.0;

        value
    }
}
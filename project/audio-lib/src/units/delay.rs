use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct DelayNode {
    buffer: Vec<f32>,
    index: usize,
    feedback: f32,
}

impl DelayNode {
    pub fn new(delay_samples: usize, feedback: f32) -> Self {
        Self {
            buffer: vec![0.0; delay_samples.max(1)],
            index: 0,
            feedback,
        }
    }
}

impl AudioNode for DelayNode {
    fn process_sample(&mut self, input: f32) -> f32 {
        let delayed = self.buffer[self.index];

        let output = input + delayed * self.feedback;

        self.buffer[self.index] = output;
        self.index = (self.index + 1) % self.buffer.len();

        output
    }
}
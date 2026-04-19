use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;   


pub struct DelayNode {
    buffer: Vec<f32>,
    index: usize,
    feedback: f32,
    input: Box<dyn AudioNode>,
}

impl DelayNode {
    pub fn new(size: usize, feedback: f32, input: Box<dyn AudioNode>) -> Self {
        Self {
            buffer: vec![0.0; size.max(1)],
            index: 0,
            feedback,
            input,
        }
    }
}

impl AudioNode for DelayNode {
    fn next_sample(&mut self) -> f32 {
        let input = self.input.next_sample();

        let delayed = self.buffer[self.index];

        let output = input + delayed * self.feedback;

        self.buffer[self.index] = output;
        self.index = (self.index + 1) % self.buffer.len();

        output
    }
}
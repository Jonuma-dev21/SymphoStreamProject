use crate::pipeline::node::AudioNode;


pub struct FilterNode {
    cut_off: f32,
    prev: f32,
    input: Box<dyn AudioNode>,
}

impl FilterNode {
    pub fn new(cut_off: f32, input: Box<dyn AudioNode>) -> Self {
        Self {
            cut_off,
            prev: 0.0,
            input,
        }
    }
}

impl AudioNode for FilterNode {
    fn next_sample(&mut self) -> f32 {
        let input = self.input.next_sample();

        let filtered = self.prev + self.cut_off * (input - self.prev);
        self.prev = filtered;

        filtered
    }
}
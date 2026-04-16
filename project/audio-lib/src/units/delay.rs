use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct DelayNode {
    pub delay_time: f32,
}

impl DelayNode {
    pub fn new(delay_time: f32) -> Self {
        Self { delay_time }
    }
}


impl AudioNode for DelayNode {
    fn process(&mut self,input: AudioBuffer) -> AudioBuffer {
        // Placeholder for delay processing logic
        input
    }
}
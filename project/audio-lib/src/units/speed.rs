use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct SpeedNode {
    speed: f32,
    counter: f32,
}

impl SpeedNode {
    pub fn new(speed: f32) -> Self {
        Self {
            speed,
            counter: 0.0,
        }
    }
}

impl AudioNode for SpeedNode {
    fn process_sample(&mut self, input: f32) -> f32 {
        self.counter += self.speed;

        if self.counter >= 1.0 {
            self.counter -= 1.0;
            input
        } else {
            0.0 
        }
    }
}
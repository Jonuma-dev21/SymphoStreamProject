use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct SpeedNode {
    pub speed: f32,
}

impl SpeedNode {
    pub fn new(speed: f32) -> Self {
        Self { speed }
    }
}

impl AudioNode for SpeedNode {
    fn process(&mut self, input: AudioBuffer) -> AudioBuffer {
        let mut output = Vec::new();
        let mut index = 0.0;

        while index < input.samples.len() as f32 - 1.0 {
            let i = index as usize;
            let fraction = index - i as f32;

            let s1 = input.samples[i];
            let s2 = input.samples[i + 1];

            let sample = s1 * (1.0 - fraction) + s2 * fraction;

            output.push(sample);

            index += self.speed;
        }

        AudioBuffer {
            samples: output,
        }
    }
}
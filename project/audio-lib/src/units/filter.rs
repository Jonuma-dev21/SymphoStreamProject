use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct FilterNode {
    pub cut_off: f32,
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
    fn process(&mut self, input: &AudioBuffer) -> AudioBuffer {
        let mut output = Vec::with_capacity(input.samples.len());

        for &sample in &input.samples {
            // filtre passe-bas simple (lissage)
            self.prev = self.prev + self.cut_off * (sample - self.prev);

            output.push(self.prev);
        }

        AudioBuffer { samples: output }
    }
}
use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct VolumeNode {
    pub gain: f32,
}

impl AudioNode for VolumeNode {
    fn process(&mut self, input: &AudioBuffer) -> AudioBuffer {
        input.map(|s| s * self.gain)
    }
}
use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct VolumeNode {
    pub gain: f32,
}

impl VolumeNode {
    pub fn new(gain: f32) -> Self {
        Self { gain }
    }
}


impl AudioNode for VolumeNode {
    fn process(&mut self,input: AudioBuffer) -> AudioBuffer {
        input.map(|s| s * self.gain)
    }
}
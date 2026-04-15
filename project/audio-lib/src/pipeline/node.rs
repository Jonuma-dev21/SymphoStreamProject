use crate::audio::AudioBuffer;

pub trait AudioNode {
    fn process(&mut self, input: &AudioBuffer) -> AudioBuffer;
}

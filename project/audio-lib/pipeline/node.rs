trait AudioNode {
    fn process(&mut self, input: &AudioBuffer) -> AudioBuffer;
}

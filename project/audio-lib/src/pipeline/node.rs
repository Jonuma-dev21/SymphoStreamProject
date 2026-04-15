use crate::audio::AudioBuffer;

pub trait AudioNode {
    fn process(&mut self, input: &AudioBuffer) -> AudioBuffer;
}

pub struct AudioPipeline {
    nodes: Vec<Box<dyn AudioNode>>,
}

impl AudioPipeline {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn add_node(&mut self, node: Box<dyn AudioNode>) {
        self.nodes.push(node);
    }

    pub fn process(&mut self, input: &AudioBuffer) -> AudioBuffer {
        let mut buffer = input.clone();
        for node in &mut self.nodes {
            buffer = node.process(&buffer);
        }
        buffer
    }
}
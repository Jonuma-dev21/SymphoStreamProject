use audio_lib::units::SourceNode;
use audio_lib::pipeline::node::AudioPipeline;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn test_sequential_read() {
        let samples = Arc::new(Mutex::new(vec![0.1, 0.2, 0.3]));
        let mut node = SourceNode::new(samples);

        let mut pipeline = AudioPipeline::new(Box::new(node));

        assert_eq!(pipeline.next_sample(), 0.1);
        assert_eq!(pipeline.next_sample(), 0.2);
        assert_eq!(pipeline.next_sample(), 0.3);
    }
}
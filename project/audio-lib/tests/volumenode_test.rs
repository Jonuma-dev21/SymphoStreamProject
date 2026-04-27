use audio_lib::units::SourceNode;
use audio_lib::units::volume::VolumeNode;
use audio_lib::pipeline::node::AudioPipeline;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn approx_eq(a: f32, b: f32, epsilon: f32) -> bool {
        (a - b).abs() < epsilon
    }

    #[test]
    fn test_sequential_read() {
        let samples = Arc::new(Mutex::new(vec![0.1, 0.2, 0.3]));
        let mut node = SourceNode::new(samples);

        let volume_node = VolumeNode::new(3.0, Box::new(node));
        let volume_handle = volume_node.get_handle();
        let mut pipeline = AudioPipeline::new(Box::new(volume_node));

        assert!(approx_eq(pipeline.next_sample(), 0.3, 1e-5));
        assert!(approx_eq(pipeline.next_sample(), 0.6, 1e-5));

        volume_handle.store(4.0_f32.to_bits(), std::sync::atomic::Ordering::Relaxed);

        assert!(approx_eq(pipeline.next_sample(), 1.2, 1e-5));
    }
}
use audio_lib::AudioBuffer;
use audio_lib::units::volume::VolumeNode;
use audio_lib::units::filter::FilterNode;
use audio_lib::pipeline::node::AudioNode; 
use audio_lib::pipeline::node::AudioPipeline;


fn main() {
    let buffer = AudioBuffer::new(vec![0.5, 1.0, -0.5]);
    let mut volume_node = VolumeNode { gain: 3.0 };
    let mut filter_node = FilterNode::new(0.1);

    let mut pipeline = AudioPipeline::new();
    pipeline.add_node(Box::new(volume_node));
    pipeline.add_node(Box::new(filter_node));

    let louder = pipeline.process(&buffer); 
    println!("{:?}", louder.samples);
}
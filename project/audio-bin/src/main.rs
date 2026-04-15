use audio_lib::AudioBuffer;
use audio_lib::units::volume::VolumeNode;
use audio_lib::pipeline::node::AudioNode; 


fn main() {
    let buffer = AudioBuffer::new(vec![0.5, 1.0, -0.5]);
    let mut volume_node = VolumeNode { gain: 3.0 };

    let louder = volume_node.process(&buffer);
    println!("{:?}", louder.samples);
}
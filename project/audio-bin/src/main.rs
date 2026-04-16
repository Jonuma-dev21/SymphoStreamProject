use audio_lib::AudioBuffer;
use audio_lib::units::volume::VolumeNode;
use audio_lib::units::filter::FilterNode;
use audio_lib::pipeline::node::AudioNode; 
use audio_lib::pipeline::node::AudioPipeline;
use audio_lib::process::process::decode_mp3;
use audio_lib::process::process::encode_wav;

///home/jonuma/Documents/Master1/S2/Cours/COA/symphostreamproject/project/ressources/nwel.mp3
fn main() {
    let samples = decode_mp3("/home/jonuma/Documents/Master1/S2/Cours/COA/symphostreamproject/project/ressources/nwel.mp3");

    let mut pipeline = AudioPipeline::new();

        pipeline.add_volume_node(VolumeNode { gain: 2.0 });
        pipeline.add_filter_node(FilterNode::new(0.01));
    
        let input_buffer = AudioBuffer { samples };
        
        let output_buffer = pipeline.process(input_buffer).clone();
    encode_wav(output_buffer.samples);

}
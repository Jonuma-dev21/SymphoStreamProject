use audio_lib::units::volume::VolumeNode;
use audio_lib::units::filter::FilterNode;
use audio_lib::units::speed::SpeedNode;
use audio_lib::pipeline::node::AudioPipeline;
use audio_lib::process::process::decode_mp3;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use audio_lib::units::volume::f32_to_atomic;
use audio_lib::units::volume::atomic_to_f32;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::Duration;



fn main() {
   
    let samples = decode_mp3("ressources/nwel.mp3");

    let samples = Arc::new(samples);
    let index = Arc::new(Mutex::new(0usize));

   
    let mut pipeline = AudioPipeline::new();
    pipeline.add_volume_node(VolumeNode::new(1.0));
    pipeline.add_filter_node(FilterNode::new(0.05));
    pipeline.add_speed_node(SpeedNode::new(1.0));

    
    let volume_handle = pipeline.get_volume_handle();

    let pipeline = Arc::new(Mutex::new(pipeline));

   
    let host = cpal::default_host();
    let device = host.default_output_device().expect("no output device");
    let config = device.default_output_config().unwrap();

    println!("la musiqque va jouer sur : {}", device.name().unwrap());

    
    let samples_clone = samples.clone();
    let index_clone = index.clone();
    let pipeline_clone = pipeline.clone();


    let stream = device.build_output_stream(
        &config.into(),
        move |output: &mut [f32], _| {
            let mut pipeline = pipeline_clone.lock().unwrap();
            let mut idx = index_clone.lock().unwrap();

            for sample in output.iter_mut() {
                
                let mut s = if *idx < samples_clone.len() {
                    let val = samples_clone[*idx];
                    *idx += 1;
                    val
                } else {
                    0.0
                };

                
                s = pipeline.process_sample(s);

                *sample = s;
            }
        },
        move |err| {
            eprintln!("Audio error: {}", err);
        },
        None,
    ).unwrap();

    stream.play().unwrap();

    
    thread::spawn(move || {
        println!("Test de Volume normal");
        thread::sleep(Duration::from_secs(20));

        println!("Volume 3 fois plus fort");
        volume_handle.store(f32_to_atomic(3.0), Ordering::Relaxed);
    });

    thread::sleep(Duration::from_secs(60));
}
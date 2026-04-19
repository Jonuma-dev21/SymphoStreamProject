use audio_lib::process::process::decode_mp3;
use audio_lib::units::source::SourceNode;
use audio_lib::units::speed::SpeedNode;
use audio_lib::units::filter::FilterNode;
use audio_lib::units::volume::VolumeNode;
use audio_lib::pipeline::node::AudioPipeline;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

fn main() {

let samples = Arc::new(decode_mp3("ressources/nwel.mp3"));

let source = SourceNode::new(samples.clone());
let seek_handle = source.get_seek_handle(); 

let speed = SpeedNode::new(1.0, Box::new(source));
let speed_handle = speed.get_handle();

let filter = FilterNode::new(0.05, Box::new(speed));

let volume = VolumeNode::new(1.0, Box::new(filter));
let volume_handle = volume.get_handle();

    let mut pipeline = AudioPipeline::new(Box::new(volume), volume_handle.clone(), speed_handle.clone());



let is_playing = Arc::new(AtomicBool::new(true));
let play_handle = is_playing.clone();

    let host = cpal::default_host();
    let device = host.default_output_device().expect("no device");
    let config = device.default_output_config().unwrap();

    println!("Audio device: {}", device.name().unwrap());
let is_playing_clone = is_playing.clone();
let stream = device.build_output_stream(
    &config.into(),
    move |output: &mut [f32], _| {
        if !is_playing_clone.load(Ordering::Relaxed) {
            
            for sample in output.iter_mut() {
                *sample = 0.0;
            }
            return;
        }

        
        for sample in output.iter_mut() {
            *sample = pipeline.next_sample();
        }
    },
    move |err| eprintln!("Audio error: {err}"),
    None,
).unwrap();

    stream.play().unwrap();

    thread::spawn(move || {
        seek_handle.store(44100 * 150, Ordering::Relaxed);
        thread::sleep(Duration::from_secs(5));

        println!("Pause");
        play_handle.store(false, Ordering::Relaxed);

        thread::sleep(Duration::from_secs(5));

        println!("Play");
        play_handle.store(true, Ordering::Relaxed);
       /* thread::sleep(Duration::from_secs(5));

        println!("Retour de 1 seconde");
        seek_handle.store(-44100*45, Ordering::Relaxed);

        thread::sleep(Duration::from_secs(5));

        println!("Speed x2 !");
        speed_handle.store(0.80f32.to_bits(), Ordering::Relaxed);

        thread::sleep(Duration::from_secs(5));

        println!("Volume max !");
        volume_handle.store(3.0f32.to_bits(), Ordering::Relaxed);*/


    });

    
    thread::sleep(Duration::from_secs(120));
}
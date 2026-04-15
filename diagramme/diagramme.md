```mermaid
classDiagram

class AudioEngine {
    - pipeline: AudioPipeline
    + run()
}

class AudioPipeline {
    - nodes: Vec~Box~dyn AudioNode~~
    + process(input: f32) f32
}

class AudioNode {
    <<trait>>
    + process(input: f32) f32
}

class Volume {
    - gain: f32
    + process(input: f32) f32
}

class Filter {
    - cutoff: f32
    + process(input: f32) f32
}

class Delay {
    - time: f32
    + process(input: f32) f32
}

AudioEngine --> AudioPipeline
AudioPipeline --> AudioNode : contains (0..*)
AudioNode <|.. Volume
AudioNode <|.. Filter
AudioNode <|.. Delay
```
use crate::audio::AudioBuffer;
use crate::pipeline::node::AudioNode;

pub struct FilterNode {
    pub cut_off: f32,
    prev: f32,
}

impl FilterNode {
    pub fn new(cut_off: f32) -> Self {
        Self {
            cut_off,
            prev: 0.0,
        }
    }
}


impl FilterNode {
    pub fn set_cut_off(&mut self, cut_off: f32) {
        self.cut_off = cut_off;
    }

    
}

impl AudioNode for FilterNode {
    fn process(&mut self, input: AudioBuffer) -> AudioBuffer {
        
         input.map(|s| {
                let filtered = self.prev + self.cut_off * (s - self.prev);
                self.prev = filtered;
                filtered
            }) 
    }
    

}
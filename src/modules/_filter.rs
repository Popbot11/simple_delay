use nih_plug::debug::*;
use core::num;
use std::array;
use std::collections::VecDeque;
use std::f32::consts;
use std::ops::{Add, Mul, Sub};


// a delay that does not have a fixed time or feedback
#[derive(Clone, Debug)]
pub struct VariableDelay {
    sample_rate: usize,
    max_time: usize,
    time: usize,
    tap_in_pos: usize,
    tap_out_pos: usize,
    feedback: f32,
    buffer: Vec<f32>
}
impl Default for VariableDelay {
    fn default() -> Self {
        Self {
            sample_rate: 0,
            max_time: 0,
            time: 0,
            tap_in_pos: 0,
            tap_out_pos: 0,
            feedback: 0.0,
            buffer: Vec::default()
        }
    }
}
impl VariableDelay {
    // no idea why sample rate is a float; it's stored that way in the high level buffer context stuff. max time is in milliseconds. 
    pub fn initialize(&mut self, sample_rate: usize, max_time: usize ) {
        self.sample_rate = sample_rate;
        self.max_time = (((max_time  / 1000) * sample_rate)) as usize;
        self.buffer = Vec::with_capacity(self.max_time + 1);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.max_time + 1).map(|_| 0.0));
    }
    pub fn process (&mut self, sample: f32, time_samp: usize, feedback: f32) -> f32 {
        // convert milliseconds to samples (floor), sample_rate is usize so cast to f32
        self.time = time_samp;

        // in / out
        let result = self.buffer[self.tap_out_pos];
        self.buffer[self.tap_in_pos] = sample + (result * feedback);
        
        // circulate buffer

        self.tap_in_pos = (self.tap_in_pos + 1) % self.max_time;
        
        self.tap_out_pos = (self.tap_in_pos - self.time + self.max_time) % self.max_time;
        self.buffer[(self.tap_out_pos - 1 + self.max_time) % self.max_time] = 0.0;

        result + sample
    }
}

#[derive(Clone, Debug)]
pub struct MultiDelay {
    sample_rate: usize, 
    max_time: usize, 
    num_delays: usize,
    delays: Vec<VariableDelay>
}
impl Default for MultiDelay {
    fn default() -> Self {
        Self {
            sample_rate: 0,
            max_time: 0,
            num_delays: 1,
            delays: vec![VariableDelay::default(); 1]
        }
    }
    
}
impl MultiDelay {
    pub fn initialize(&mut self, sample_rate: usize, max_time: usize, num_delays: usize) {
        self.sample_rate = sample_rate;
        self.max_time = max_time;
        self.num_delays = num_delays;
        self.delays = vec![VariableDelay{
            sample_rate: self.sample_rate,
            max_time: (((max_time  / 1000) * sample_rate)) as usize,
            time: 0,
            tap_in_pos: 0,
            tap_out_pos: 0,
            feedback: 0.0,
            buffer: Vec::with_capacity(self.max_time + 1)
        }; num_delays]
    }

    pub fn reset(&mut self) {
        for delay in &mut self.delays {
            delay.reset();
        }
    }

    pub fn process(&mut self, sample: f32, time_min: usize, time_max: usize, feedback_min: f32, feedback_max: f32) -> f32 {
        let mut result: f32 = 0.0;
        let times: Vec<usize> = (0..self.num_delays).map(|i| 
            ( 
                (i*time_max - i*time_min) 
                / 
                (self.num_delays - 1)
            ) + time_min
        ).collect();
        // let times: Vec<usize> = (0..self.num_delays).map(|x| x + time_max).collect();
        
        for i in 0..self.num_delays {
            result = result + self.delays[i].process(sample, times[i], feedback_min);
        }
        result / (self.num_delays as f32)

    }
}

use nih_plug::debug::*;
use std::collections::VecDeque;
use std::f32::consts;
use std::ops::{Add, Mul, Sub};


// A very simple single sample delay
#[derive(Clone, Copy, Debug)]
pub struct SampleDelay<T> {
    s1: T
}
impl<T: SimdType> Default for SampleDelay<T> {
    fn default() -> Self {
        Self {
            s1: T::from_f32(0.0)
        }
    }
}
impl<T: SimdType> SampleDelay<T> {
    pub fn reset(&mut self) {
        self.s1 = T::from_f32(0.0);
    }
    
    pub fn process (&mut self, sample: T) -> T {
        let result = self.s1;
        self.s1 = sample;
        result
    }
}


// A delay that doesn't have feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct BuffDelay<T> {
    time: usize,
    buffer: VecDeque<T>
}
impl<T:SimdType> Default for BuffDelay<T> {
    fn default() -> Self {
        Self {
            time: 0,
            buffer: VecDeque::default()
        }
    }
}
impl<T: SimdType> BuffDelay<T> {
    pub fn initialize(&mut self, time: usize) {
        self.time = time;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| T::from_f32(0.0)));
    }

    pub fn process (&mut self, sample: T) -> T {
        // add sample to back of queue
        
        // pop sample from front of queue, return
        self.buffer.push_back(sample);
        self.buffer.pop_front().unwrap_or(T::from_f32(0.0))
    }
}

// a delay that does have a fixed feedback, and is of a fixed time
#[derive(Clone, Debug)]
pub struct FeedbackBuffDelay<T> {
    time: usize,
    feedback: f32,
    buffer: VecDeque<T>
}
impl<T:SimdType> Default for FeedbackBuffDelay<T> {
    fn default() -> Self {
        Self {
            time: 0,
            feedback: 0.0,
            buffer: VecDeque::default()
        }
    }
}
impl<T: SimdType> FeedbackBuffDelay<T> {
    pub fn initialize(&mut self, time: usize, feedback: f32) {
        self.time = time;
        self.feedback = feedback;
        self.buffer = VecDeque::with_capacity(time);
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
        self.buffer.extend((0..self.time).map(|_| T::from_f32(0.0)));
    }

    pub fn process (&mut self, sample: T) -> T {
        
        // pop sample from front of queue, return
        let result = self.buffer.pop_front().unwrap_or(T::from_f32(0.0));

        // add sample to back of queue, plus result multiplied by the feedback coeff 
        self.buffer.push_back(sample + (result * T::from_f32(self.feedback)));
        
        result
    }
}



// Simd impl stuff
pub trait SimdType:
    Mul<Output = Self> + Sub<Output = Self> + Add<Output = Self> + Copy + Sized
{
    fn from_f32(value: f32) -> Self;
}
impl SimdType for f32 {
    #[inline(always)]
    fn from_f32(value: f32) -> Self {
        value
    }
}
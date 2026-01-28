// the boilerplate for working with a single simple buffer


// Pseudocode:
// fields:
    // buffer: vec<T>
    // writePos: usize
    // readPos: usize

// init(sample_rate: usize, length: f32)
    // take sample rate, general maximum buffer length in seconds,
    // calculate max length in samples using sample rate
    // find next highest power of 2, set buffer length to be that
    // this is so that you can use a bitmask and integer overflow instead of modulo, which is an expensive operation
// write()

// read()

// readLerp()

use core::f32;
// step()
    // move write and read positions forwards in the buffer
use std::ops::{Add, Mul, Sub};

use nih_plug::buffer;


// a simple utility struct to handle efficiently incrementing the buffer index 
#[derive(Clone, Debug)]
pub struct BufferIndex {
    i: u32,
    mask: u32,
    size: u32,
}
impl Default for BufferIndex {
    fn default() -> Self {
        Self { i: 0, mask: 0, size: 0}
    }
}
impl BufferIndex {
    pub fn new(&mut self, max_len: u32) -> Self {
        Self {
            i: self.i,
            mask: (1 << 32 - (max_len - 1).leading_zeros()) - 1,
            size: max_len
        }
    }

    pub fn new_ms(&mut self, sample_rate: f32, max_len_ms: f32) -> Self{
        // convert time from ms to samples
        self.size = ((max_len_ms  * sample_rate / 1000.).floor()) as u32;
        // self.mask = (1 << 32 - (self.size - 1).leading_zeros()) - 1;
        Self {
            i: self.i,
            mask: (1 << 32 - (self.size - 1).leading_zeros()) - 1,
            size: self.size
        }
    }

    pub fn incr(&mut self) -> u32 {
        self.i = (self.i+1) & self.mask;
        self.i
    }
}


#[derive(Clone, Debug)]
pub struct DelayBuffer {
    buffer: Vec<f32>,
    pos_write: BufferIndex,
}
impl Default for DelayBuffer {
    fn default() -> Self {
        Self {
            buffer: Vec::default(),
            pos_write: BufferIndex::default(),
        }
    }
}
impl DelayBuffer{
    // max len in ms
    fn init(&mut self, sample_rate: f32, max_len_ms: f32) {
        // self.pos_write = 

        // bitmask for modulo, store in struct
        
    }

    // fn tap_in() {

    // }   

    // fn tap_out() -> T {

    // }

    // fn tap_out_lerp() {

    // }


}


// pub trait SimdType:
//     Mul<Output = Self> + Sub<Output = Self> + Add<Output = Self> + Copy + Sized
// {
//     fn from_f32(value: f32) -> Self;
// }
// impl SimdType for f32 {
//     #[inline(always)]
//     fn from_f32(value: f32) -> Self {
//         value
//     }
// }
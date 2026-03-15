

pub trait ChainNode {
    fn process(&self) -> f32;
}


pub struct Multiply {
    pub siga: f32,
    pub sigb: f32,
}
impl ChainNode for Multiply {
    fn process(&self) ->  f32{
        self.siga * self.sigb
    }
}
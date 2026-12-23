use std::fmt::Debug;

pub trait ValueType: Debug {}
#[derive(Debug)]
pub struct ValueBox<T: ValueType>(Box<T>);

#[derive(Debug)]
pub struct Number(pub f64);
impl ValueType for Number {}

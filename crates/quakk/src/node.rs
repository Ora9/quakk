use std::fmt::Debug;

use crate::value::Number;

pub trait Node: Debug {
    fn evaluate<T: NodeOutput<Node = Self>>(&self, lasy: Number) -> Number
    where
        Self: Sized,
    {
        T::evaluate(self, lasy)
    }
}

pub trait NodeOutput: Debug {
    type Node: Node;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number
    where
        Self: Sized;
}

pub trait NodeInput: Debug {
    type Node: Node;

    // fn mutate(node: &Self::Node);
}

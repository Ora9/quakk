use std::fmt::Debug;

struct Graph {
    nodes: Vec<Box<dyn Node>>,
}

pub trait ValueType: Debug {}
pub struct ValueBox<T: ValueType>(Box<T>);

#[derive(Debug)]
pub struct Number(pub f64);
impl ValueType for Number {}

pub trait Node: Debug {
    fn evaluate<T: NodeEvaluate<Node = Self>>(&self, lasy: Number) -> Number
    where
        Self: Sized,
    {
        T::evaluate(self, lasy)
    }
}

pub trait NodeEvaluate {
    type Node: Node;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number;
}

#[derive(Debug)]
pub struct SplitNode {
    pub x: Number,
}

impl Node for SplitNode {}

pub struct SplitNodeOutA;

impl NodeEvaluate for SplitNodeOutA {
    type Node = SplitNode;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number {
        Number(5.3)
    }
}

pub struct SplitNodeOutB;

impl NodeEvaluate for SplitNodeOutB {
    type Node = SplitNode;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number {
        Number(lasy.0 + node.x.0)
    }
}

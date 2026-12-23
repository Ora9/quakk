use std::{fmt::Debug, marker::PhantomData};

pub mod graph;
pub use graph::{Graph, Vertex};

pub mod id;
pub use id::{NodeId, SourceId, TargetId};

pub mod value;
pub use value::{Number, ValueBox, ValueType};

pub mod node;
pub use node::{Node, NodeInput, NodeOutput};

#[derive(Debug)]
pub struct SplitNode {
    pub x: Number,
}

impl Node for SplitNode {}

#[derive(Debug)]
pub struct SplitNodeIn;

impl NodeInput for SplitNodeIn {
    type Node = SplitNode;

    // fn mutate(node: &Self::Node) {
    //
    // }
}

#[derive(Debug)]
pub struct SplitNodeOutA;

impl NodeOutput for SplitNodeOutA {
    type Node = SplitNode;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number {
        Number(5.3)
    }
}

#[derive(Debug)]
pub struct SplitNodeOutB;

impl NodeOutput for SplitNodeOutB {
    type Node = SplitNode;

    fn evaluate(node: &Self::Node, lasy: Number) -> Number {
        Number(lasy.0 + node.x.0)
    }
}

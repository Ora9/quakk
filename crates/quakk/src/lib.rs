use std::{fmt::Debug, marker::PhantomData};

pub mod graph {
    use crate::{Node, NodeId, SourceId, TargetId, ValueType};

    pub struct Graph {
        nodes: Vec<Box<dyn Node>>,
    }

    pub struct Edge<T: ValueType> {
        source: SourceId<T>,
        target: TargetId<T>,
    }
}

pub use graph::Edge;

pub mod id {
    use std::marker::PhantomData;

    use crate::ValueType;

    pub struct NodeId {
        // TODO: might want to consider updating to u64 or larger ?
        id: u32,
    }

    pub struct TargetId<T: ValueType> {
        id: u32,
        _type: PhantomData<T>,
    }

    pub struct SourceId<T: ValueType> {
        id: u32,
        _type: PhantomData<T>,
    }
}

pub use id::{NodeId, SourceId, TargetId};

pub mod value {
    use std::fmt::Debug;

    pub trait ValueType: Debug {}
    pub struct ValueBox<T: ValueType>(Box<T>);

    #[derive(Debug)]
    pub struct Number(pub f64);
    impl ValueType for Number {}
}

pub use value::{Number, ValueBox, ValueType};

pub mod node {
    use std::fmt::Debug;

    use crate::value::Number;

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
}

pub use node::{Node, NodeEvaluate};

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

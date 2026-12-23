use std::{fmt::Debug, marker::PhantomData};

pub mod graph {
    use std::collections::HashMap;

    use crate::{Node, NodeId, SourceId, SplitNode, TargetId, ValueType};

    #[derive(Debug, Default)]
    pub struct Graph {
        vertices: HashMap<NodeId, Vertex<dyn Node>>,

        // SAFETY: this value must only :
        // - grow (`node_id.checked_increment()`)
        // - be `None` when no nodes is inserted yet
        last_id: Option<NodeId>,
    }

    impl Graph {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn insert_vertex(&mut self, vertex: Vertex<dyn Node>) -> NodeId {
            let node_id = self.next_id();
            self.vertices.insert(node_id, vertex);

            node_id
        }

        pub fn insert_node(&mut self, node: Box<dyn Node>) -> NodeId {
            self.insert_vertex(Vertex::new(node))
        }

        /// Create a new id (that is not already present)
        pub fn next_id(&mut self) -> NodeId {
            // SAFETY: assume that self.last_id respect contract defined in `Graph` declaration
            // Otherwise we might overwrite already inserted nodes
            let next_id = self
                .last_id
                .unwrap_or(NodeId::ZERO)
                .checked_increment()
                .expect("could not produce a new id");

            self.last_id = Some(next_id);
            next_id
        }
    }

    #[derive(Debug)]
    pub struct Vertex<N: Node + ?Sized> {
        node: Box<N>,
        inputs: HashMap<TargetId<N>, SourceId<dyn Node>>,
        outputs: HashMap<SourceId<N>, TargetId<dyn Node>>,
    }

    impl Vertex<dyn Node> {
        pub fn new(node: Box<dyn Node>) -> Self {
            Self {
                node,
                inputs: HashMap::new(),
                outputs: HashMap::new(),
            }
        }
    }
}

// pub use graph::Edge;

pub mod id {
    use std::marker::PhantomData;

    use crate::{Node, NodeOutput, ValueType, node::NodeInput};

    #[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
    pub struct NodeId {
        // TODO: might want to consider updating to u64 or larger ?
        id: u32,
    }

    impl NodeId {
        pub(crate) const ZERO: Self = Self { id: 0 };

        pub fn new(id: u32) -> Self {
            Self { id }
        }

        #[must_use]
        pub(crate) fn checked_increment(&self) -> Option<Self> {
            self.id.checked_add(1).map(|id| Self { id })
        }
    }

    #[derive(Debug)]
    pub struct TargetId<N: Node + ?Sized> {
        node_id: NodeId,
        target_id: Box<dyn NodeInput<Node = N>>,
    }

    impl<N: Node> TargetId<N> {
        pub fn new(node_id: NodeId, target_id: Box<dyn NodeInput<Node = N>>) -> Self {
            Self { node_id, target_id }
        }
    }

    #[derive(Debug)]
    pub struct SourceId<N: Node + ?Sized> {
        node_id: NodeId,
        source_id: Box<dyn NodeOutput<Node = N>>,
    }

    impl<N: Node> SourceId<N> {
        pub fn new(node_id: NodeId, source_id: Box<dyn NodeOutput<Node = N>>) -> Self {
            Self { node_id, source_id }
        }
    }
}

pub use id::{NodeId, SourceId, TargetId};

pub mod value {
    use std::fmt::Debug;

    pub trait ValueType: Debug {}
    #[derive(Debug)]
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
}

pub use node::{Node, NodeOutput};

use crate::node::NodeInput;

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

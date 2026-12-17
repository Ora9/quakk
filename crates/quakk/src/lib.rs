struct Graph;

trait Value {}
struct ValueBox<T: Value>(Box<T>);

trait NodeOutput {
    type OutId;

    fn evaluate(out_id: Self::OutId) -> impl Value;
}

struct Number(f64);

impl Value for Number {}

struct SplitNode;
enum SplitOutId {
    OutA,
    OutB,
}

impl NodeOutput for SplitNode {
    type OutId = SplitOutId;

    fn evaluate(out_id: Self::OutId) -> impl Value {
        match out_id {
            SplitOutId::OutA => Number(56.5),
            SplitOutId::OutB => Number(0.0005),
        }
    }
}

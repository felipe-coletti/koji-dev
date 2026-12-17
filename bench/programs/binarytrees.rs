// The same program as binarytrees.kj, in Rust: a leaf is a variant without a box.

enum Tree {
    Leaf,
    Node(Box<Tree>, Box<Tree>),
}

fn make(depth: u32) -> Tree {
    if depth == 0 {
        return Tree::Node(Box::new(Tree::Leaf), Box::new(Tree::Leaf));
    }

    Tree::Node(Box::new(make(depth - 1)), Box::new(make(depth - 1)))
}

fn count(tree: &Tree) -> i64 {
    match tree {
        Tree::Leaf => 0,
        Tree::Node(left, right) => 1 + count(left) + count(right),
    }
}

fn main() {
    let max_depth = 16;
    println!("stretch: {}", count(&make(max_depth + 1)));
    let long_lived = make(max_depth);

    for depth in (4..=max_depth).step_by(2) {
        let iterations: i64 = 1 << (max_depth - depth + 4);
        let mut total = 0;

        for _ in 0..iterations {
            total += count(&make(depth));
        }

        println!("{} trees of depth {}: {}", iterations, depth, total);
    }

    println!("long lived: {}", count(&long_lived));
}

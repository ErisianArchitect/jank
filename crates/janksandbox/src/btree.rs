
/*
enum BTreeNode<K: Key, V> {
    // A node that was flushed to storage, and would need to be loaded again to
    // be read or written.
    // A node is not flushed until all of its children are flushed.
    // Nodes are flushed when they leave the cache.
    // Nodes are placed in the cache when they are furthest from the root but has no
    // unflushed children. When they are in the cache, they are being prepared to be
    // unloaded.
    Flushed(NodeID),
    Node(BTreeNode<K, V>),
}
*/

pub trait Key: Sized + 'static + Ord + Clone {}

impl<T: Sized + 'static + Ord + Clone> Key for T {}

#[derive(Debug, Clone)]
struct BTreeInternalNode<K: Key, V> {
    keys: Vec<K>,
    children: Vec<BTreeChildNode<K, V>>
}

#[derive(Debug, Clone)]
enum BTreeNodeKind<K: Key, V> {
    Internal(BTreeInternalNode<K, V>),
    Leaf(V),
}

#[derive(Debug, Clone)]
struct BTreeChildNode<K: Key, V> {
    // placed inside a box so it can be moved around inside an array quickly.
    inner: Box<BTreeNodeKind<K, V>>,
}

#[derive(Debug, Clone)]
struct BTreeNodeInner<K: Key, V> {
    keys: Vec<K>,
    children: Vec<BTreeNodeKind<K, V>>
}

#[derive(Debug, Clone)]
pub struct BTreeNode<K: Key, V> {
    inner: Box<BTreeNodeInner<K, V>>,
}
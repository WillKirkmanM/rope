use std::fmt;

/// The Node type represents a piece of the Rope tree.
#[derive(Clone, Debug)]
enum RopeNode {
    /// A leaf node containing a raw string fragment.
    Leaf(String),
    /// An internal node pointing to two children.
    /// `weight` is the length of the `left` child's subtree.
    Internal {
        left: Box<RopeNode>,
        right: Box<RopeNode>,
        weight: usize,
    },
}

impl RopeNode {
    /// Returns the total length of the text in this subtree.
    fn len(&self) -> usize {
        match self {
            RopeNode::Leaf(s) => s.len(),
            RopeNode::Internal { right, weight, .. } => weight + right.len(),
        }
    }

    /// Fetches the character at a specific byte index.
    fn byte_at(&self, index: usize) -> Option<u8> {
        match self {
            RopeNode::Leaf(s) => {
                if index < s.len() {
                    Some(s.as_bytes()[index])
                } else {
                    None
                }
            }
            RopeNode::Internal { left, right, weight } => {
                if index < *weight {
                    left.byte_at(index)
                } else {
                    right.byte_at(index - weight)
                }
            }
        }
    }
}

/// The public Rope data structure.
pub struct Rope {
    root: Box<RopeNode>,
}

impl Rope {
    /// Create a new Rope from a standard String.
    pub fn new(s: String) -> Self {
        Rope {
            root: Box::new(RopeNode::Leaf(s)),
        }
    }

    /// Returns the total byte length of the rope.
    pub fn len(&self) -> usize {
        self.root.len()
    }

    /// Concatenates two ropes into one.
    /// This is an O(1) operation (ignoring balancing logic).
    pub fn concat(left: Rope, right: Rope) -> Rope {
        let left_len = left.len();
        Rope {
            root: Box::new(RopeNode::Internal {
                left: left.root,
                right: right.root,
                weight: left_len,
            }),
        }
    }

    /// Splits the rope into two ropes at the given index.
    /// Returns (Left Rope, Right Rope).
    /// Complexity: O(log n)
    pub fn split(self, index: usize) -> (Rope, Rope) {
        let (left_node, right_node) = Self::split_node(self.root, index);
        (Rope { root: left_node }, Rope { root: right_node })
    }

    /// Recursive helper to split nodes.
    fn split_node(node: Box<RopeNode>, idx: usize) -> (Box<RopeNode>, Box<RopeNode>) {
        match *node {
            RopeNode::Leaf(s) => {
                // Ensure we don't split inside a UTF-8 character boundary in production code.
                // Here we assume valid split points for simplicity.
                let split_idx = idx.min(s.len());
                let left_str = s[..split_idx].to_string();
                let right_str = s[split_idx..].to_string();
                (Box::new(RopeNode::Leaf(left_str)), Box::new(RopeNode::Leaf(right_str)))
            }
            RopeNode::Internal { left, right, weight } => {
                if idx < weight {
                    // Split point is in the left child
                    let (left_part, right_part) = Self::split_node(left, idx);
                    // The new right side is: (Right part of split) + (Original Right)
                    let new_right_weight = right_part.len();
                    let new_right = Box::new(RopeNode::Internal {
                        left: right_part,
                        right,
                        weight: new_right_weight,
                    });
                    (left_part, new_right)
                } else {
                    // Split point is in the right child
                    let (left_part, right_part) = Self::split_node(right, idx - weight);
                    // The new left side is: (Original Left) + (Left part of split)
                    let new_left = Box::new(RopeNode::Internal {
                        left,
                        right: left_part,
                        weight,
                    });
                    (new_left, right_part)
                }
            }
        }
    }

    /// Inserts a string at the specified index.
    /// Complexity: O(log n)
    pub fn insert(self, idx: usize, text: &str) -> Rope {
        let (left, right) = self.split(idx);
        let middle = Rope::new(text.to_string());
        Rope::concat(Rope::concat(left, middle), right)
    }

    /// Deletes a range of text [start..end).
    /// Complexity: O(log n)
    pub fn delete(self, start: usize, end: usize) -> Rope {
        if start >= end {
            return self;
        }
        let (left, right_part) = self.split(start);
        let (_, final_right) = right_part.split(end - start);
        Rope::concat(left, final_right)
    }

    /// Converts the Rope back into a String.
    pub fn to_string(&self) -> String {
        let mut result = String::with_capacity(self.len());
        Self::collect_string(&self.root, &mut result);
        result
    }

    fn collect_string(node: &RopeNode, buffer: &mut String) {
        match node {
            RopeNode::Leaf(s) => buffer.push_str(s),
            RopeNode::Internal { left, right, .. } => {
                Self::collect_string(left, buffer);
                Self::collect_string(right, buffer);
            }
        }
    }
}

// Implement Display for easy printing
impl fmt::Display for Rope {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

fn main() {
    // 1. Creation
    let doc = Rope::new(String::from("Hello World"));
    println!("Original: '{}'", doc);

    // 2. Insertion
    // Insert " Beautiful" at index 5 (after "Hello")
    let doc = doc.insert(5, " Beautiful");
    println!("After Insert: '{}'", doc); 
    // Output: Hello Beautiful World

    // 3. Deletion
    // Delete "Beautiful " (length 10) starting at index 5
    // Note: ' ' is at index 5, 'B' is at 6.
    // "Hello Beautiful World"
    //        ^         ^
    //      start      end
    let doc = doc.delete(5, 15); 
    println!("After Delete: '{}'", doc);
    // Output: Hello World

    // 4. Concatenation
    let append = Rope::new(String::from(" from Rope!"));
    let doc = Rope::concat(doc, append);
    println!("Final: '{}'", doc);
    // Output: Hello World from Rope!
}
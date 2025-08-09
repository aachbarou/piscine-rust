
#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Box<Node<T>>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> List<T> {
        List { head: None }
    }

    pub fn push(&mut self, value: T) {
        let new_node = Box::new(Node {
            value,
            next: self.head.take(),
        });
        self.head = Some(new_node);
    }

    pub fn pop(&mut self) {
        if let Some(old_head) = self.head.take() {
            self.head = old_head.next;
        }
    }

    pub fn len(&self) -> usize {
        let mut count = 0;
        let mut current_node = &self.head;
        
        while let Some(node) = current_node {
            count += 1;
            current_node = &node.next;
        }
        count
    }
}
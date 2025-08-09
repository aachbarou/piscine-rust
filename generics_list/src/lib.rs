use std::mem;

#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Box<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T : Default > List<T> {
    pub fn new() -> List<T> {
        List {
            head: Box::new(Node { value : T::default() , next: None }),
        }
    }

     pub fn push(&mut self, value: T) {
        let new_node = Box::new(Node { value, next: None });
        let old_head = mem::replace(&mut self.head, new_node);
        self.head.next = Some(old_head);
    }

    pub fn pop(&mut self) -> Option<T> {
        match self.head.next.take() {
            Some(next_node) => {
                let old_head = std::mem::replace(&mut self.head, next_node);
                Some(old_head.value)
            }
            None => None, 
        }
    }

    pub fn len(&self) -> usize {
        let mut count = 0; 
        let mut current = &self.head;

        while let Some(ref next) = current.next {
            count += 1;
            current = next;
        }
        count
    }
}
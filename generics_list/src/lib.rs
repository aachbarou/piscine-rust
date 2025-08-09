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
    List {
        head : None 
    }
}

    pub fn push(&mut self, value: T) -> Option<T>  {
        let  oldhead  = self.head.take() ;
       let  nnode = Box::new(Node{
            value  :  value , 
            next : oldhead  
       });
       self.head  =  Some(nnode) ;
      // self.head.take()
      None 
    }

    pub fn pop(&mut self) ->  Option<T>  {
        let last  = self.head.take() ;
       if let Some(mut node) = last {
        self.head = node.next.take();
        Some(node.value)
    }else {
        None 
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

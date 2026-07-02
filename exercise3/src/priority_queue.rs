use std::fmt::Debug;
use std::hash::Hash;

mod print_tree;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HeapId(pub u32);

impl HeapId {
    #[allow(dead_code)]
    pub fn as_usize(self) -> usize {
        self.0 as usize
    }
}

impl From<usize> for HeapId {
    fn from(value: usize) -> Self {
        HeapId(u32::try_from(value).unwrap())
    }
}

impl From<u32> for HeapId {
    fn from(value: u32) -> Self {
        HeapId(value)
    }
}

impl From<HeapId> for usize {
    fn from(value: HeapId) -> Self {
        value.0 as usize
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code, clippy::len_without_is_empty)]
pub struct AddressableHeap<PriorityT> {
    heap: Vec<(HeapId, PriorityT)>,
    id_to_position: Vec<u32>,
}

impl<PriorityT: Ord + Copy + Debug> AddressableHeap<PriorityT> {
    pub fn new(max_size: usize) -> Self {
        assert!(max_size <= u32::MAX as usize);
        Self {
            id_to_position: vec![u32::MAX; max_size],

            heap: Vec::with_capacity(max_size),
        }
    }

    pub fn len(&self) -> usize {
        self.heap.len()
    }

    pub fn contains(&self, id: HeapId) -> bool {
        if id.as_usize() >= self.id_to_position.len() {
            return false;
        }
        self.id_to_position[id.as_usize()] != u32::MAX
    }
    pub fn top(&self) -> Option<(HeapId, PriorityT)> {
        if self.heap.is_empty() {
            return None;
        }
        Some(self.heap[0])
    }

    pub fn pop(&mut self) -> Option<(HeapId, PriorityT)> {
        if self.heap.is_empty() {
            return None;
        }
        let top = self.heap[0];
        let last = self.heap.pop().unwrap();
        self.id_to_position[top.0.as_usize()] = u32::MAX;
        if !self.heap.is_empty() {
            self.heap[0] = last;
            self.id_to_position[last.0.as_usize()] = 0;
            self.sift_down(0);
        }
        Some(top)
    }

    /// panics if id >= max_size or if id is already contained
    pub fn insert(&mut self, id: HeapId, priority: PriorityT) {
        // id.as_usize() < self.id_to_position.len();
        assert!(!self.contains(id));
        let new_position = self.heap.len();
        self.heap.push((id, priority));
        self.id_to_position[id.as_usize()] = new_position as u32;
        self.sift_up(new_position);
    }

    pub fn get_priority(&self, id: HeapId) -> Option<PriorityT> {
        if !self.contains(id) {
            return None;
        }
        Some(self.heap[self.id_to_position[id.as_usize()] as usize].1)
    }

    /// panics if id is not contained
    pub fn update_priority(&mut self, id: HeapId, priority: PriorityT) {
        assert!(self.contains(id));
        let old_priority = self.heap[self.id_to_position[id.as_usize()] as usize].1;
        self.heap[self.id_to_position[id.as_usize()] as usize].1 = priority;
        if priority > old_priority {
            self.sift_up(self.id_to_position[id.as_usize()] as usize);
        } else if priority < old_priority {
            self.sift_down(self.id_to_position[id.as_usize()] as usize);
        }
    }

    fn swap(&mut self, index_first: usize, index_second: usize) {
        self.id_to_position[self.heap[index_first].0.as_usize()] = index_second as u32;
        self.id_to_position[self.heap[index_second].0.as_usize()] = index_first as u32;
        self.heap.swap(index_first, index_second);
    }

    fn sift_up(&mut self, mut current_index: usize) {
        while current_index > 0 {
            if self.heap[current_index].1 <= self.heap[(current_index - 1) / 2].1 {
                break;
            }
            let parent = (current_index - 1) / 2;
            self.swap(current_index, parent);
            current_index = parent;
        }
    }
    fn sift_down(&mut self, mut current_index: usize) {
        loop {
            let right = 2 * current_index + 2;
            let left = 2 * current_index + 1;
            let mut to_change_index = current_index;

            if left < self.heap.len() && self.heap[left].1 > self.heap[to_change_index].1 {
                to_change_index = left;
            }
            if right < self.heap.len() && self.heap[right].1 > self.heap[to_change_index].1 {
                to_change_index = right;
            }
            if to_change_index == current_index {
                break;
            }
            self.swap(to_change_index, current_index);
            current_index = to_change_index;
        }
    }
}

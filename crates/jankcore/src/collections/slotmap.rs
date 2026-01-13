

#[derive(Debug, Clone, Copy)]
pub struct Slot<T> {
    value: T,
    lookup_index: usize,
}


pub struct SlotMap<T> {
    slots: Vec<Slot<T>>,
    // usize is index for `slots`.
    lookup: Vec<usize>,
    // usize is index for `lookup`. Elements are never removed from `lookup`.
    freelist: Vec<usize>,
}

impl<T> SlotMap<T> {
    pub const fn new() -> Self {
        Self {
            slots: Vec::new(),
            lookup: Vec::new(),
            freelist: Vec::new(),
        }
    }
    
    pub fn with_capacity(slots_capacity: usize, freelist_capacity: usize) -> Self {
        Self {
            slots: Vec::with_capacity(slots_capacity),
            lookup: Vec::with_capacity(slots_capacity),
            freelist: Vec::with_capacity(freelist_capacity),
        }
    }
}
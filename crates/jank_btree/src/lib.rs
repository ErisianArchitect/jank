/*
Requirements:
- Page Based Table
- Page Manager (Page Based Table)
    - Free List
    - Virtual Table [Remaps virtual offsets into physical offsets]
- 
Page = [u8; 4096]
File<T> {
    // The header for the specific file type.
    file_type_header: Header<T>,
    jank_header: Header<Jank>,
    data: [Page],
}

FreeList {
    // <start_offset, end_offset>
    starts: BTree<u64, u64>,
    // <end_offset, start_offset>
    ends: BTree<u64, u64>,
    // <size_in_pages, <start_offset, end_offset>>
    sized: BTree<u64, BTree<u64, u64>>
}

FreeList {
    tree: BTree<(u64, u64), >
}
*/
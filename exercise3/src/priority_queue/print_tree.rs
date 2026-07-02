use crate::HeapId;

#[allow(dead_code)]
pub fn print_tree<PriorityT: Ord + Copy + core::fmt::Debug>(heap: &[(HeapId, PriorityT)]) {
    if heap.is_empty() {
        println!("Empty heap");
        return;
    }

    let depth = (heap.len() as f64).log2().ceil() as usize;
    let element_width = 4; // Width for each element display

    let mut level = 0;
    let mut level_start = 0;

    while level_start < heap.len() {
        let level_size = (1 << level).min(heap.len() - level_start);
        let level_end = level_start + level_size;

        // Calculate spacing for this level
        let spaces_between = element_width * (1 << ((depth - level).max(1) - 1));
        let left_margin = spaces_between / 2;

        // Print IDs
        print!("{}", " ".repeat(left_margin));

        #[allow(clippy::needless_range_loop)]
        for i in level_start..level_end {
            let (id, _) = heap[i];
            print!("{:^4}", id.0);
            if i < level_end - 1 {
                print!("{}", " ".repeat(spaces_between - element_width));
            }
        }
        println!();

        // Print priorities
        print!("{}", " ".repeat(left_margin));

        #[allow(clippy::needless_range_loop)]
        for i in level_start..level_end {
            let (_, priority) = heap[i];
            print!("{priority:p^4?}");
            if i < level_end - 1 {
                print!("{}", " ".repeat(spaces_between - element_width));
            }
        }
        println!();
        println!(); // Extra line between levels

        level += 1;
        level_start = level_end;
    }
}

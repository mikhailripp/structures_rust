# Rust Efficient Data Processing Engine

A collection of performance-optimized data structures and algorithms implemented in Rust. The project focuses on algorithmic efficiency, custom memory layouts, and hardware acceleration to process data and queries in sublinear time.

## Key Components

* Addressable Priority Queue: A custom Max-Heap implementation that supports O(1) lookups and O(log N) priority updates by maintaining an internal ID-to-position mapping.
* In-Memory Query Engine: A database-like system managing relational entities (Companies and Tasks). It combines HashMaps and B-Trees to execute complex range queries, filtering, and dynamic priority tracking in sublinear time.
* SIMD Parentheses Matcher: A high-throughput text analyzer that validates balanced parentheses using 256-bit AVX2 vector instructions (via the `wide` crate).
* ASCII Frequency Analyzer: An optimized character counting and sorting module.

## Technical Highlights

* Sublinear Time Complexity: Heavy use of secondary indices (BTreeMap) and HashSets to prevent full-table scans during updates and range queries.
* Lazy Evaluation & Dynamic Updates: The engine automatically recalculates and shifts hierarchical task priorities in the heap whenever underlying entity metrics change.
* Hardware-Level Optimization: Replaced standard scalar loops with portable SIMD operations for text parsing to meet strict execution time baselines.

## Technologies Used

* Rust
* AVX2 / SIMD Operations
* Custom Iterators and Data Structures

## Workflow
Check for compile errors: cargo check
Code formatting: cargo fmt
Linting: cargo clippy
Executing the provided tests: cargo test [--test {test_0_char_counting/test_1_parentheses/test_2_priority_queue/test_3_company_queries/test_4_task_queries}]
Executing the provided benchmarks: cargo bench [--bench {counting/parentheses/heapsort/dijkstra/queries}]
Note: compilation artifacts are typically located in target/release/deps/

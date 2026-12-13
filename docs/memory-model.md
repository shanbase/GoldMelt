# Gold memory behavior

Melt does not implement ownership or borrowing checks, garbage collection, or a memory-safety guarantee. Local scalar variables use compiler-generated stack slots. Arrays and string concatenation allocate through the platform C runtime; the current compiler does not free these buffers before process exit. String literals refer to static LLVM constants. Arrays carry a length and data pointer and trap when an index is outside their bounds.

Programs should keep large arrays and repeated string concatenation in mind because these allocations remain live until the program exits. The absence of ownership rules and cleanup means Gold code must not be described as memory-safe.

A future memory model needs explicit ownership, borrowing, collection or deterministic cleanup, and validation before any memory-safety guarantee can be made.

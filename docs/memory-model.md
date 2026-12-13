# Gold memory behavior

Melt does not implement ownership or borrowing checks, garbage collection, or a memory-safety guarantee. Local scalar variables use compiler-generated stack slots. String literals refer to static LLVM constants. String concatenation allocates a new buffer with the platform C runtime; the current compiler does not free these buffers before process exit.

Programs should keep concatenation of large strings in mind because these allocations remain live until the program exits. The absence of ownership rules and cleanup means Gold code must not be described as memory-safe.

A future memory model needs explicit ownership, borrowing, collection or deterministic cleanup, and validation before any memory-safety guarantee can be made.

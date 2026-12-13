# Gold memory model status

The first Melt release has no ownership or borrowing checker. Local values are stored in compiler-generated stack slots; strings refer to static LLVM global constants. Gold code must not be described as memory-safe in this release. There is no garbage collector, but this fact alone does not establish memory safety.

The planned memory model introduces ownership, immutable and mutable borrows, lifetime validation where needed, and data-race prevention before claiming memory safety. Those checks must be implemented and tested before the guarantee is made.

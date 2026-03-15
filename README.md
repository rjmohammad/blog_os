# blog_os

This project follows along with
[Writing an OS in Rust](https://os.phil-opp.com/) from Philipp Oppermann's blog
to learn how to build kernels and the Rust language at the same time.

## A Freestanding Rust Binary

https://os.phil-opp.com/freestanding-rust-binary/

A freestanding Rust binary is an executable that can run without an underlying
operating system. This is essential for writing an OS kernel, as we can't rely
on OS abstractions like threads, files, or networking. Instead, we use Rust's
core features like ownership, pattern matching, and iterators, while disabling
the standard library with `#![no_std]`.

**Explanations**:
- **Freestanding/Bare-Metal Executable**: An executable that runs directly on hardware without an OS. It can't use OS services like file I/O or threading.
- **Standard Library (std)**: Rust's standard library providing high-level abstractions. It depends on the OS, so we disable it with `no_std` for kernels.
- **Core Library**: A subset of std available in `no_std` environments, including primitives, collections, and traits like ownership and borrowing.

## What We've Learned/Done So Far

1. **Disables std lib**: Added the `#![no_std]` attribute to disable automatic
   linking of the Rust standard library. The standard library depends on OS
   features, which aren't available in a kernel environment. This removes access
   to functions like `println!`, which rely on standard output.

2. **Add panic handler & setup abort on panic**:
   - Implemented a custom panic handler using the `#[panic_handler]` attribute,
     as the standard library's handler isn't available in `no_std`.
   - The panic handler is a diverging function (returns `!`) that loops
     indefinitely, since there's no OS to handle panics.
   - Added `panic = "abort"` to both dev and release profiles in Cargo.toml to
     disable stack unwinding, which requires OS-specific libraries like
     libunwind. Aborting on panic reduces binary size and simplifies the kernel.
   
   **Explanations**:
   - **Panic Handler**: A function called when a panic occurs. In standard Rust, it prints an error and unwinds the stack. In `no_std`, we must provide our own.
   - **Diverging Function**: A function that never returns, indicated by the `!` return type. Useful for functions like panic handlers or infinite loops.
   - **Stack Unwinding**: The process of cleaning up stack variables by running their destructors when a panic occurs. This allows the program to continue or exit gracefully.
   - **eh_personality**: A language item (special function) required for stack unwinding. It implements the exception handling personality routine, which decides how to handle exceptions during unwinding.
   - **Why skip unwinding?**: Unwinding requires OS-specific libraries (e.g., libunwind on Linux, structured exception handling on Windows). Since we're building a kernel without an OS, we can't use these. Aborting on panic is simpler, smaller, and sufficient for bare-metal environments.

3. **Disable test and bench for rust-analyzer**:
   - Configured the binary in Cargo.toml with `test = false` and `bench = false`
     to prevent rust-analyzer from checking test and benchmark targets.
   - This avoids "duplicate lang item" errors, as the test framework depends on
     std, which conflicts with our `no_std` setup.

4. **Add new entry point**:
   - Added `#![no_main]` to disable the default Rust entry point chain (crt0 →
     Rust runtime → main). [crt0 = C runtime zero]
   - Defined a custom `_start` function as the entry point, marked with
     `#[unsafe(no_mangle)]` and `extern "C"` to use the C calling convention and
     ensure the name isn't mangled.
   - The function is diverging and loops indefinitely, as freestanding binaries
     don't return to an OS.
   
   **Explanations**:
   - **no_main**: Disables the automatic generation of a main function and the Rust runtime setup. Normally, Rust programs start with crt0, then the Rust runtime, then main. For bare-metal, we skip this.
   - **crt0 (C Runtime Zero)**: The C runtime library that sets up the environment for a C program, including creating a stack, placing arguments in registers, and calling the program's entry point.
   - **_start**: The default entry point name expected by linkers for most systems. By naming our function `_start`, we override the OS's entry point.
   - **extern "C"**: Specifies the C calling convention, which defines how function arguments are passed and return values handled. Ensures compatibility with C code and linkers.
   - **no_mangle**: Prevents the Rust compiler from name mangling, which generates unique names for functions to avoid conflicts. We need the exact name `_start` for the linker.
   - **Diverging Function**: As explained above, a function that never returns, marked with `!`. Essential for entry points that don't exit.


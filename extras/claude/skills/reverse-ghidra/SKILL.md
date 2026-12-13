---
name: reverse-ghidra
description: Reverse engineering C++ binaries with Ghidra: structs, offsets, ABI, and addresses.
---
# Reverse engineering

## Rules
- Fidelity before pretty code: pointer size (8 B on x86-64), alignment, padding, endianness, and real offsets.
- Write every address (`// 0x1403A2F10`) next to the function or struct.
- Separate facts (seen in the disassembly or decompiler) from hypotheses, and mark them.
- Do not publish dumps or copyrighted material.

## Method
1. Strings and xrefs → candidate function → argument and return types.
2. Rebuild structs field by field with offsets; validate `sizeof` with array stride and padding.
3. SysV AMD64 convention (rdi, rsi, rdx, rcx, r8, r9; return rax) unless proven otherwise.
4. Vtables by slot offset; name by use.
5. Confirm every type through a second path.

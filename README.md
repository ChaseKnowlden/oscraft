# oscraft

## Boot ABI

The `oscraft-abi` crate provides freestanding Rust types for the x86-64 UEFI loader-to-kernel handoff. The same schema generates a C11 header for consumers of that interface.

```sh
cargo build --lib
mkdir -p target/sysroot/usr/include/oscraft
cargo run --quiet --bin oscraft-headers > target/sysroot/usr/include/oscraft/boot.h
```

For revision 1, the loader sets `size` to the byte size of `BootHandoff` and `revision` to `BOOT_ABI_REVISION`. The memory map address points to `memory_map_count` records, spaced `memory_map_entry_size` bytes apart. Use the size of `MemoryRegion` for that stride and set each record's `reserved` field to zero. Region lengths are in bytes.

Addresses are physical byte addresses. A zero framebuffer, ACPI RSDP, or initramfs address indicates that the corresponding data is absent. An absent initramfs also has a zero size. The framebuffer address points to a `Framebuffer` descriptor. Its stride is measured in bytes and its pixel format describes channel order in memory.

The generated header checks the size, alignment, and field offsets of every record against the Rust layout when compiled.

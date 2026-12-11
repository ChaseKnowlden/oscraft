# Oscraft Roadmap

Oscraft is a Rust operating system for x86-64 UEFI PCs. The first target is
QEMU with OVMF, a serial console, and virtio devices.

## Bootstrap policy

Build the loader, kernel, libc, assembler, linker, binary utilities, and C
compiler in Rust. Keep Linux and its headers, GRUB, Glibc, GNU Binutils, GCC,
and their runtimes out of Oscraft builds and releases.

Use a pinned Rust toolchain with LLVM and bundled LLD on macOS or Linux,
matching the development hosts for oscraft-binutils.
Move target linking and object tooling to Oscraft as they mature. Keep upstream
rustc and LLVM through the native Rust bootstrap. Define an Oscraft ABI and add
POSIX source interfaces as ports require them. Use
[Linux From Scratch](https://www.linuxfromscratch.org/lfs/view/systemd/) as a
reference for build sequencing and port dependencies.

## Milestones

| Milestone | Scope | Done when |
| --- | --- | --- |
| M0 · Reproducible build | Pin host tools and QEMU/OVMF. Add build, image, and test commands with serial log capture. | A clean checkout on macOS or Linux passes host tests and produces reproducible build fixtures. |
| M1 · Boot | Load the ELF kernel from the EFI System Partition with the original UEFI loader and the versioned boot ABI. Set up early memory, exceptions, and serial output. | OVMF boots the kernel, reports a deliberate exception, and shuts down the VM. |
| M2 · Static userspace | Add isolated address spaces, scheduling, syscalls, static ELF execution, an initramfs, and a serial shell. | A shell pipeline runs and its processes are reaped. |
| M3 · Original SDK | Build the x86-64 assembler, ELF and PE linker, binary utilities, C compiler, libc, and target sysroot. | Oscraft tools link the bootable kernel and build a C program that runs in the guest. |
| M4 · System services | Add virtio block storage, a persistent filesystem, service supervision, unprivileged login, and signed package updates. | Files survive reboot, a failed service restarts, and an interrupted update rolls back. |
| M5 · Network and release | Add virtio networking, sockets, DNS, and TLS. Publish installable images with checksums, source provenance, and a recovery path. | The guest retrieves a package over verified TLS, and clean-install, upgrade, and recovery tests pass. |
| M6 · Native development | Run the SDK in the guest, rebuild selected components from pinned inputs, and bring up an Oscraft-hosted Rust toolchain. | The guest rebuilds tools and selected packages and verifies their output manifest. |

Add host and guest tests as each milestone lands. Expand dynamic linking,
developer tooling, upstream ports, and hardware coverage as concrete needs
arise.

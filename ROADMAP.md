# Oscraft Roadmap

Oscraft is a Rust operating system for x86-64 PCs with UEFI firmware.
The first supported machine is QEMU with OVMF and virtio devices.
All checklist items describe planned work. The repository starts with a README.

## Scope and bootstrap policy

- Build the kernel, UEFI loader, C library, assembler, linker, binary utilities, and C compiler from scratch in Rust.
- Keep the Linux kernel and its headers, GRUB, Glibc, GNU Binutils, GCC, and their runtime components out of the Oscraft build and release artifacts.
- Use a pinned, prebuilt Windows MSVC-hosted Rust toolchain as the stage-zero seed, with LLVM code generation and Rust's bundled LLD where needed.
- Replace stage-zero target linking and object manipulation with Oscraft tools as they mature.
- Keep upstream rustc and its LLVM backend for Rust compilation until the native Rust toolchain milestone.
- Build the project C compiler separately. Stage-zero Rust compilation breaks the bootstrap cycle.
- Target a documented Oscraft ABI, with selected POSIX source interfaces as concrete ports require them.

## Linux From Scratch references

- [LFS systemd book](https://www.linuxfromscratch.org/lfs/view/systemd/) supplies the staged build and system integration model.
- [LFS package inventory](https://www.linuxfromscratch.org/lfs/view/systemd/chapter03/packages.html) supplies the port and feature candidates.
- [LFS dependency appendix](https://www.linuxfromscratch.org/lfs/view/systemd/appendices/dependencies.html) helps identify build-time dependencies.
- Package names in milestone reference lines indicate the corresponding upstream package, behavior reference, or functional equivalent.
- Pin and license-review actual ports independently. Each port enters the image after its build, runtime, and test dependencies pass.

The milestone order follows dependencies. Each exit gate defines the evidence required to advance.

## 01. Repository and build contracts

Create a reproducible path from source checkout to host-side fixtures.

- [ ] **Workspace**
  - Split loader, kernel, ABI, host tools, and target programs into separate crates.
  - Keep architecture-independent data structures in libraries testable on the host.

- [ ] **Toolchain seed**
  - Pin the Rust release, target support, and emulator versions in the build manifest.
  - Verify downloads by digest and record the origin of each supplied binary.

- [ ] **Build entry points**
  - Define commands for host tests, target compilation, image creation, and VM boot.
  - Point all outputs at an explicit build directory.

- [ ] **Target separation**
  - Use separate host and target Cargo environments to prevent accidental host linking.
  - Reject undocumented environment inputs in release build jobs.

- [ ] **Source policy**
  - Record licenses and provenance for vendored crates and package recipes.
  - Document the specifications and test fixtures used for original implementations.

- [ ] **VM harness**
  - Capture serial logs, enforce a timeout, and decode a guest exit status.
  - Give parallel jobs separate disk images and serial endpoints.

- [ ] **Reproducibility**
  - Fix timestamps, path remapping, and archive ordering for build fixtures.
  - Compare two clean fixture builds and preserve differing manifests when they disagree.

- [ ] **Image tooling**
  - Build a host-side Rust command to inspect and assemble initial GPT and FAT images.
  - Round-trip partition offsets, sector sizes, and directory entries in fixtures.

**LFS references** — LFS build stages, build environment, test suites.
**Exit gate** — A clean Windows checkout builds and tests the initial workspace from the pinned seed.

## 02. Original UEFI loader

Load a versioned kernel image from an EFI System Partition.

- [ ] **Firmware entry**
  - Emit a PE32+ EFI application with the x64 UEFI calling convention.
  - Install it at the removable-media path on the development image.

- [ ] **Boot configuration**
  - Define image paths and command-line options in a bounded configuration format.
  - Give missing configuration a deterministic default and explicit diagnostics.

- [ ] **Kernel file**
  - Read the ELF kernel using the loaded image's device and firmware filesystem services.
  - Reject truncated headers, integer overflow, and segments outside the source image.

- [ ] **Segment mapping**
  - Reserve physical pages and copy loadable segments with zeroed BSS tails.
  - Build page permissions from segment flags and refuse writable executable segments.

- [ ] **Boot protocol**
  - Define a versioned handoff structure with fixed-width fields and explicit alignment.
  - Include descriptors for memory, framebuffer, initramfs, and ACPI when present.

- [ ] **Firmware transition**
  - Preallocate storage for the last memory map before exiting boot services.
  - Retry a stale map key without allocating or logging through firmware during the retry.

- [ ] **CPU handoff**
  - Set an aligned kernel stack, page-table root, and explicit register contract.
  - Validate kernel entry bounds and map every retained handoff buffer.

- [ ] **Failure reporting**
  - Assign serial error codes for firmware, file, validation, and allocation failures.
  - Test missing kernel, unsupported protocol revision, and incorrect ELF architecture.

**LFS references** — GRUB and the LFS boot chapter, function replaced by the Oscraft loader.
**Exit gate** — OVMF reaches the kernel entry point on both a clean image and an image with malformed optional metadata.

## 03. Kernel entry and machine setup

Establish Rust kernel entry and deterministic exception handling.

- [ ] **Freestanding target**
  - Compile the kernel with core, panic abort, and a documented code model.
  - Disable red-zone use where interrupt handlers can interrupt kernel code.

- [ ] **Entry checks**
  - Validate handoff size, revision, and every required address range.
  - Reserve loader-owned pages until their contents have been copied or retired.

- [ ] **Descriptor tables**
  - Install the GDT and TSS with distinct privilege stacks.
  - Use a dedicated stack for double fault handling and validate its guard page.

- [ ] **Exception entry**
  - Generate assembly stubs with a normalized trap frame.
  - Test exception classes with and without hardware-pushed error codes.

- [ ] **Fault reporting**
  - Log vector, instruction pointer, fault address, and a bounded traceback.
  - Make the panic path survive an unavailable heap or a held console lock.

- [ ] **Interrupt controller**
  - Discover the local APIC and initialize external interrupt routing when available.
  - Track vector ownership and acknowledge interrupts after servicing their source.

- [ ] **Machine shutdown**
  - Offer an emulator exit path and an architecture shutdown interface.
  - Report unsupported power operations through the control console.

- [ ] **Kernel interfaces**
  - Publish Oscraft-authored headers and Rust ABI types from one schema.
  - Check that user-visible layouts match across compiler languages.

**LFS references** — Linux kernel and Linux API headers, function replaced by Oscraft.
**Exit gate** — The kernel prints its build ID, handles a deliberate exception, and shuts down the test VM.

## 04. Physical and virtual memory

Build memory isolation and safe resource ownership.

- [ ] **Physical map**
  - Normalize firmware ranges and exclude MMIO, firmware, and kernel pages.
  - Admit reclaimed boot-service pages only after the loader contract permits it.

- [ ] **Page allocator**
  - Start with a boot allocator and transition to an owned physical page allocator.
  - Test exhaustion, splitting, alignment, and coalescing.

- [ ] **Page tables**
  - Define independent kernel and user mapping permissions with checked address ranges.
  - Reserve canonical address holes and enable NX where supported.

- [ ] **Address spaces**
  - Manage user page tables and reclaim owned frames on process exit.
  - Map shared kernel ranges supervisor-only and keep user mappings out of them.

- [ ] **Kernel heap**
  - Introduce a fallible allocator with small-object and large-allocation paths.
  - Run randomized allocation traces and verify accounting after teardown.

- [ ] **User copies**
  - Centralize checked copies across the privilege boundary.
  - Handle faults and partial copies consistently for spans that cross page boundaries.

- [ ] **Memory mapping**
  - Add anonymous mappings and explicit protection changes.
  - Flush stale translations after unmap or permission reduction.

- [ ] **DMA memory**
  - Create pinned DMA buffers with explicit lifetime and alignment.
  - Separate device addresses from virtual pointers and reserve bounce-buffer support.

**LFS references** — Linux memory management and LFS filesystem staging.
**Exit gate** — Allocation stress completes and user mapping tests preserve kernel memory boundaries.

## 05. Tasks, timers, and synchronization

Run concurrent tasks with explicit blocking and resource limits.

- [ ] **Contexts**
  - Save the register state required by the context-switch contract.
  - Initialize floating-point state before first user entry and preserve it across switches.

- [ ] **Scheduler**
  - Start with round-robin scheduling on one CPU.
  - Separate ready, blocked, stopped, and exited states and assert valid transitions.

- [ ] **Timekeeping**
  - Expose monotonic time and a separately maintained wall clock.
  - Verify monotonic increments under emulator pause and timer recalibration.

- [ ] **Wait queues**
  - Support timed and interruptible waits with coordinated state transitions.
  - Exercise wakeup before sleep and completion concurrent with timeout.

- [ ] **Synchronization**
  - Define interrupt-safe spin locks and sleepable mutexes.
  - Document lock ordering and enforce contexts where blocking is permitted.

- [ ] **Task limits**
  - Bound process slots, stacks, pending events, and open descriptors.
  - Return actionable errors when limits are reached and release quota on exit.

- [ ] **SMP groundwork**
  - Define per-CPU state and isolate assumptions in the single-CPU scheduler.
  - Defer multiple active CPUs until interrupt routing and TLB invalidation are ready.

- [ ] **Process snapshots**
  - Export versioned records for task identity, state, and memory counters.
  - Build native process listing and tree tools with Procps-ng and Psmisc as behavior references.

**LFS references** — Procps-ng, Psmisc, and Linux process interfaces.
**Exit gate** — Two user tasks make progress and timer, interrupt, and cancellation tests complete.

## 06. System calls and executable loading

Execute a statically linked user program through the Oscraft ABI.

- [ ] **Call convention**
  - Define the register convention, syscall numbers, and return-code representation.
  - Specify which registers survive a call and validate the return instruction state.

- [ ] **User return**
  - Configure entry and return paths with a trusted kernel stack.
  - Check canonical return addresses and sanitize caller-controlled flags.

- [ ] **ELF exec**
  - Validate program headers, entry points, segment overlaps, and access flags.
  - Map loadable segments with overflow checks and zero page tails.

- [ ] **Initial stack**
  - Publish stack alignment, argc, argv, environment, and auxiliary vector layout.
  - Bound argument totals and sanitize inherited launch state where required.

- [ ] **Handles**
  - Define descriptor tables and shared open-object lifetimes.
  - Implement duplication, close-on-exec, and inheritance rules.

- [ ] **Lifecycle**
  - Implement spawn, exec, exit, wait, parent assignment, and orphan reaping.
  - Make failed exec leave the old process image intact.

- [ ] **Signals**
  - Add a minimal set of termination and interruption events.
  - Support checked user signal frames when a concrete port needs handlers.

- [ ] **ABI checks**
  - Generate syscall probes in Rust and C and capture expected error codes.
  - Run equivalent tests for bad pointers, unknown operations, and interrupted calls.

**LFS references** — Linux API headers, Elfutils, and Glibc startup.
**Exit gate** — A fixture writes to stdout, exits with a known status, and leaves its parent able to reap it.

## 07. Devices, console, and block I/O

Support the boot VM with built-in drivers and a serial terminal.

- [ ] **Device discovery**
  - Enumerate PCI through the supported firmware-described configuration mechanism.
  - Validate BAR lengths and handle unsupported device types explicitly.

- [ ] **Driver lifecycle**
  - Define probe, activate, quiesce, and removal states.
  - Keep the first driver set statically linked with clear ownership of interrupts.

- [ ] **Virtio transport**
  - Negotiate supported features before initializing queues.
  - Check queue sizes, DMA alignment, and completion IDs before consuming responses.

- [ ] **Block requests**
  - Implement bounded asynchronous read, write, and flush.
  - Publish the alignment and durability guarantees presented to filesystems.

- [ ] **Serial console**
  - Provide input, output, and a separate panic-safe path.
  - Add flow control and test ring-buffer overflow behavior under sustained output.

- [ ] **Terminal discipline**
  - Implement canonical input, raw mode, echo, and terminal window size.
  - Connect Ctrl-C behavior to process groups after signal delivery is available.

- [ ] **Keyboard and display**
  - Keep serial as the first interactive console and add virtio input later.
  - Expose a framebuffer console only after pixel formats and stride are validated.

- [ ] **Device records**
  - Expose a bounded device registry with stable identifiers.
  - Build enumeration tools and defer the loadable module role represented by Kmod.

**LFS references** — Kbd, Util-linux, Kmod, and the LFS device chapter.
**Exit gate** — The guest lists its console and virtio block device and passes I/O error injection tests.

## 08. VFS, ramdisk, and persistent storage

Mount an initramfs and an explicitly supported persistent filesystem.

- [ ] **Path resolution**
  - Specify relative paths, root, trailing separators, and symbolic link bounds.
  - Test concurrent rename and lookup across mount boundaries.

- [ ] **Open files**
  - Implement read, write, seek, directory iteration, and metadata operations.
  - Share file offsets across duplicated descriptors and serialize append writes.

- [ ] **Mount tables**
  - Maintain filesystem roots and mountpoint ownership.
  - Reject busy unmounts cleanly and verify reference counts after failure.

- [ ] **Initramfs**
  - Choose a constrained ustar profile and build a bounded archive reader.
  - Enforce path containment before exposing archive entries through the VFS.

- [ ] **Temporary filesystem**
  - Implement RAM-backed files, directories, and mount quotas.
  - Measure accounting for sparse writes, truncation, and unlink of open files.

- [ ] **Persistent filesystem**
  - Document the supported ext2 features and begin with read-only access.
  - Reject unsupported on-disk feature flags, then add writes behind explicit opt-in.

- [ ] **Disk consistency**
  - Define metadata ordering and preserve flush errors for callers of sync.
  - Reopen images after each injected write failure and check them with an independent fixture.

- [ ] **Filesystem tools**
  - Implement native mount and inspection commands with a small recovery CLI.
  - Use E2fsprogs images and checks as interoperability references.

**LFS references** — Tar, E2fsprogs, and Util-linux.
**Exit gate** — A guest boots from initramfs, persists a file to disk, and reads it after reboot.

## 09. Original assembler and ELF libraries

Turn a documented x86-64 assembly subset into deterministic ELF relocatable objects.

- [ ] **Source syntax**
  - Choose Intel syntax and publish the accepted directives and operand forms.
  - Add structured diagnostics with source ranges and stable exit status.

- [ ] **Encoder**
  - Implement prefixes, REX, ModRM, SIB, immediates, and displacement forms.
  - Test boundary encodings for signed displacements and extended registers.

- [ ] **Layout**
  - Resolve labels, sections, alignment, and local branch offsets in distinct passes.
  - Apply a documented branch-width policy to keep builds deterministic.

- [ ] **Relocations**
  - Emit x86-64 ELF RELA records for supported external references.
  - Reject forms with unsupported relocation types or out-of-range addends.

- [ ] **Object serialization**
  - Write ELF headers, string tables, and symbol tables from owned records.
  - Specify ordering rules for sections and locally scoped symbols.

- [ ] **Object parsing**
  - Implement checked slices and validated indexes for ELF64 input.
  - Reuse the parser in binary tools and preserve error locations.

- [ ] **Assembly fixtures**
  - Cover loader transition, syscall wrappers, and context-switch stubs.
  - Compare instruction bytes with a known-good independent encoding.

- [ ] **Integration**
  - Use the assembler for at least one required kernel boot stub.
  - Keep unsupported syntax out of target source until implemented and tested.

**LFS references** — GNU Binutils assembler and Elfutils, roles addressed by Oscraft tools.
**Exit gate** — The assembler reproduces expected instruction bytes and passes object fixtures to the project linker.

## 10. Original linker and binary utilities

Own target static linking and the binary inspection pipeline.

- [ ] **Symbol resolution**
  - Implement local, global, weak, and undefined symbol rules.
  - Report duplicate strong definitions and unresolved references with object paths.

- [ ] **Archive extraction**
  - Index members and pull needed objects in documented order.
  - Bound rescans for mutually dependent archive groups.

- [ ] **Relocation application**
  - Implement the absolute and PC-relative relocations emitted by the seed and assembler.
  - Detect overflow before writing relocated fields.

- [ ] **Segment layout**
  - Map named input sections to loadable ELF segments with explicit permissions.
  - Support entry address, alignment, BSS sizing, and deterministic memory maps.

- [ ] **PE output**
  - Implement the limited PE32+ layout required by the EFI loader.
  - Check section alignment, subsystem, entry RVA, and base relocations in OVMF.

- [ ] **Binary utilities**
  - Add archive creation, symbol listing, header dumps, and supported disassembly.
  - Implement section extraction and debug stripping with explicit format validation.

- [ ] **Linker diagnostics**
  - Emit a symbol and segment map for kernel and userspace builds.
  - Test missing symbols, unexpected relocations, and deterministic link outputs.

- [ ] **Stage-zero handoff**
  - Route release target linking through the Oscraft linker once fixtures pass.
  - Audit every compiler invocation for implicit startup objects and default libraries.

**LFS references** — Binutils ld, ar, nm, readelf, objcopy, strip, and objdump roles.
**Exit gate** — The original linker produces the bootable kernel and a runnable static user program.

## 11. Original C compiler and builtins

Compile a controlled C subset for native programs and curated package ports.

- [ ] **Preprocessor**
  - Implement includes, guards, conditionals, and object and function macros.
  - Define search roots and test expansion order, token pasting, and stringification.

- [ ] **C parser**
  - Implement declarations, expressions, statements, and translation units.
  - Track typedef names and source spans for parser diagnostics.

- [ ] **Type checking**
  - Cover scalar types, arrays, pointers, aggregates, and function prototypes.
  - Implement integer promotions and issue errors for unsupported features.

- [ ] **Intermediate representation**
  - Lower checked programs to basic blocks with explicit side effects.
  - Validate block terminators, value types, and use-before-definition rules.

- [ ] **Code generation**
  - Emit x86-64 assembly for the project assembler with a simple allocator.
  - Implement System V calls, stack alignment, aggregate passing, and variadic calls as needed.

- [ ] **Compiler runtime**
  - Provide checked project-owned helpers for required integer arithmetic and memory operations.
  - Inspect undefined symbols and audit every generated helper call.

- [ ] **Driver**
  - Implement compile-only, assembly output, preprocessing, and executable link modes.
  - Support response files and keep target include and library paths inside the sysroot.

- [ ] **Conformance growth**
  - Add feature tests driven by real libc and package requirements.
  - Publish supported language and ABI features before claiming broader C compatibility.

**LFS references** — GCC, libgcc, and GCC's toolchain build stages.
**Exit gate** — The Oscraft C compiler builds and runs a C fixture against the original libc.

## 12. Original libc and target sysroot

Supply a static C library written in Rust and a stable header surface for early ports.

- [ ] **Header layout**
  - Define supported headers and feature macros for the initial C profile.
  - Generate machine-sized types and constants from the Oscraft ABI definitions.

- [ ] **Startup objects**
  - Write process entry, constructor iteration, exit processing, and status forwarding.
  - Test argc, environment, stack alignment, and exit-handler ordering.

- [ ] **Memory and strings**
  - Implement core byte, string, conversion, and character functions.
  - Cover overlapping memmove, zero-length inputs, and boundary values.

- [ ] **Allocator**
  - Expose malloc, calloc, realloc, and free over native memory mappings.
  - Check multiplication overflow, failure preservation, and alignment.

- [ ] **I/O and errno**
  - Implement file descriptor wrappers, buffered streams, and errno translation.
  - Test short I/O, EOF, seek interaction, and stream close failures.

- [ ] **Process and time**
  - Provide the subset used by the first configure scripts and native builds.
  - Document process launch, environment mutation, clock semantics, and sleep interruption.

- [ ] **Threads and locale**
  - Add TLS and pthread operations when kernel primitives can support them.
  - Start with the C locale and add encoding or locale data with explicit tests.

- [ ] **Sysroot distribution**
  - Install headers, startup objects, libraries, and target metadata under one root.
  - Scan binaries and link maps for external runtime dependencies.

**LFS references** — Glibc, Man-pages, and the LFS temporary sysroot.
**Exit gate** — C and Rust callers agree on layouts and complete startup, file I/O, and shutdown probes.

## 13. Rust userspace SDK and build tools

Make it possible to build and install native software from a documented SDK.

- [ ] **Rust platform**
  - Define an Oscraft target specification and a minimal syscall-backed runtime crate.
  - Exercise core, alloc, a global allocator, and panic behavior before porting std.

- [ ] **Standard library**
  - Map Rust file, time, environment, process, and thread abstractions to native interfaces.
  - Track unsupported APIs with explicit target tests and error behavior.

- [ ] **SDK exports**
  - Package the Rust target definition, C sysroot, link tools, and sample projects.
  - Ship symbol maps and cross-debug information with matching build IDs.

- [ ] **Build graphs**
  - Port Ninja for simple dependency graphs after its C++ requirements are available.
  - Use a Rust build command for initial graphs and consider Make for adopted packages.

- [ ] **Package metadata**
  - Port Pkgconf or implement the required pkg-config query subset.
  - Resolve metadata with the target sysroot and reject host paths.

- [ ] **Build scripts**
  - Support target configuration without executing guest programs on the host.
  - Use explicit feature answers and run required probes inside an emulator.

- [ ] **Language boundary**
  - Generate small example interfaces covering buffers, handles, and callbacks.
  - Test ABI layout and ownership rules across Rust and C.

- [ ] **Dependency audits**
  - Publish build, test, host, and target dependencies per package.
  - Check that cross-build artifacts contain target objects of the expected machine type.

**LFS references** — Make, Ninja, Pkgconf, M4, and the LFS temporary toolchain.
**Exit gate** — A clean SDK build packages and runs a Rust command and a multi-file C project.

## 14. Shell, terminal, and base commands

Boot to a useful native command line with predictable behavior.

- [ ] **First shell**
  - Implement a Rust shell with quoting, expansions, builtins, redirection, and pipelines.
  - Document the supported grammar and fixture-test parsing and exit status.

- [ ] **Job handling**
  - Add process groups and foreground terminal ownership.
  - Test interrupt delivery and terminal recovery when a foreground task exits.

- [ ] **Core file commands**
  - Implement ls, cat, cp, mv, rm, mkdir, and pwd using the native VFS APIs.
  - Check cross-filesystem moves, symlinks, and diagnostic status codes.

- [ ] **Text and status commands**
  - Supply head, tail, wc, sort, env, and basic process inspection.
  - Set stable output for scripts and exercise pipe backpressure.

- [ ] **Traversal**
  - Implement a find subset with depth limits and explicit symlink behavior.
  - Test directory traversal while entries are being renamed.

- [ ] **Interactive editing**
  - Provide history and bounded line editing, then evaluate Readline source compatibility.
  - Keep history opt-in for privileged or recovery sessions.

- [ ] **Terminal capabilities**
  - Ship a minimal terminfo database and test a selected Ncurses profile.
  - Capture terminal modes across normal exit, interruption, and application failure.

- [ ] **Shell portability**
  - Port Bash once the libc, PTY, signal, and job-control requirements are covered.
  - Use shell behavior fixtures to track scripts that can run on either shell.

**LFS references** — Bash, Coreutils, Findutils, Kbd, Ncurses, and Readline.
**Exit gate** — A user can navigate files, run a pipeline, inspect errors, and shut down the guest.

## 15. Compression, archives, and updates

Distribute deterministic system images and packages with bounded decoding.

- [ ] **Codec matrix**
  - Use one archive compression format for the initial package manager.
  - Evaluate Zlib and Zstd first, with Gzip, Bzip2, Xz, and Lz4 driven by consumers.

- [ ] **Archive profile**
  - Fix path encoding, metadata policy, ordering, and timestamp rules.
  - Test malformed headers and inputs that exceed declared size limits.

- [ ] **Package format**
  - Define version, dependencies, file ownership, permissions, and content digests.
  - Validate metadata before writing files to disk.

- [ ] **Solver**
  - Resolve architecture and version constraints deterministically.
  - Report cycles, conflicts, and unavailable versions without changing installed state.

- [ ] **Transactions**
  - Stage updates in a separate tree or slot and switch only after validation.
  - Record enough durable state for recovery after interruption.

- [ ] **Trust**
  - Verify signed repository manifests with a reviewed implementation.
  - Specify key rotation and reject expired or rolled-back metadata.

- [ ] **Rollback**
  - Preserve a bootable prior image and record boot success separately from installation.
  - Test rollback when the new init or early mount fails.

- [ ] **Codec ports**
  - Use upstream interoperability vectors and pin recipe versions and licenses.
  - Compare decoded checksums across each supported archive format.

**LFS references** — Tar, Gzip, Zlib, Bzip2, Xz, Lz4, and Zstd.
**Exit gate** — A verified update installs and rolls back after simulated power loss.

## 16. Init, configuration, and device events

Start and supervise services with native Oscraft interfaces.

- [ ] **PID 1**
  - Mount essential filesystems, load machine configuration, and reap children.
  - Provide a recovery shell when required services fail to start.

- [ ] **Service graph**
  - Model required and ordering dependencies separately.
  - Reject dependency cycles and display the units responsible.

- [ ] **Supervision**
  - Define readiness, timeouts, restart limits, and termination behavior.
  - Preserve exit states and prevent repeated failure from blocking recovery.

- [ ] **Logging**
  - Collect bounded service logs with timestamps and stable service identities.
  - Support serial export and rotation on persistent storage.

- [ ] **IPC**
  - Implement local message channels with credential and handle transfer semantics.
  - Evaluate a D-Bus port only after local sockets and credential requirements pass.

- [ ] **Device events**
  - Publish enumerated device changes through an authenticated local interface.
  - Test coldplug ordering and dropped event recovery with a full inventory refresh.

- [ ] **Machine settings**
  - Define mounts, hostname, console, clock, locale, and default shell configuration.
  - Validate full configuration before applying changes.

- [ ] **Lifecycle commands**
  - Expose native status, start, stop, restart, and shutdown controls.
  - Require appropriate rights and include failed dependency information in status output.

**LFS references** — Systemd, D-Bus, Kmod, and the LFS system configuration chapter.
**Exit gate** — A signed image reaches the login target, restarts a failed service, and shuts down cleanly.

## 17. Users, permissions, and isolation

Support unprivileged login and separate system-service identities.

- [ ] **Credentials**
  - Attach user and group IDs to processes and enforce them in kernel authorization.
  - Define saved identities and clear dangerous inherited state on privileged transitions.

- [ ] **Access checks**
  - Implement ownership, mode bits, directory search, and sticky directories.
  - Apply the same access rules to path lookup and descriptor-based operations.

- [ ] **Accounts**
  - Use versioned local account and group formats with atomic update tools.
  - Restrict credential record access and test lockout or disable behavior.

- [ ] **Authentication**
  - Choose a reviewed password-hashing implementation and define migration policy.
  - Use Libxcrypt as a candidate where its algorithms and API meet the requirements.

- [ ] **Extended metadata**
  - Add extended attributes and ACLs when persistent metadata supports them.
  - Track behavior against Attr and Acl fixtures and reject unsupported namespaces.

- [ ] **Privilege granularity**
  - Add explicit rights for service operations that need limited authority.
  - Use Libcap as a reference while defining Oscraft credential and handle semantics.

- [ ] **Session ownership**
  - Track terminal, environment, resource limits, and parent service for each login.
  - Clear inherited control handles when starting an unprivileged session.

- [ ] **Isolation checks**
  - Exercise user memory isolation, descriptor inheritance, and mount access.
  - Retain tests for previously observed authorization regressions.

**LFS references** — Shadow, Libxcrypt, Attr, Acl, and Libcap.
**Exit gate** — An unprivileged account cannot read protected files or acquire privileged handles.

## 18. Networking and TLS readiness

Support a VM network, a native socket API, and a reviewed TLS client port.

- [ ] **Network device**
  - Implement virtio-net queue setup, frame bounds, and link-state reporting.
  - Test queue saturation and malformed completion metadata.

- [ ] **Link and IP**
  - Implement Ethernet, ARP, IPv4, and ICMP for the first network profile.
  - Add IPv6 neighbor discovery and address configuration as a separately tested profile.

- [ ] **Transport**
  - Implement bounded UDP and stateful TCP with timer-driven retransmission.
  - Test half-close, timeouts, resets, and flow control against a VM peer.

- [ ] **Socket API**
  - Provide endpoint creation, bind, connect, listen, accept, and readiness polling.
  - Define blocking and nonblocking behavior for concurrent close and timeout.

- [ ] **Configuration**
  - Store routes and addresses and expose native administration commands.
  - Use IPRoute2 as a behavior reference and ship selected Iana-Etc protocol data.

- [ ] **Names and leases**
  - Add DHCP and a resolver with bounded messages and configurable search paths.
  - Test lease expiration, failed DNS servers, and cache expiry.

- [ ] **Randomness and time**
  - Expose a strong random source only after entropy initialization.
  - Validate the wall clock before clients rely on certificate date checks.

- [ ] **TLS port**
  - Build a reviewed OpenSSL profile after sockets, time, entropy, and libc tests pass.
  - Check trust-store installation, hostname validation, and certificate renewal paths.

**LFS references** — IPRoute2, Inetutils, Iana-Etc, and OpenSSL.
**Exit gate** — The guest acquires a test network configuration, resolves a name, and completes a verified TLS request.

## 19. Text processing, documentation, and editor ports

Enable source inspection, simple transformations, and offline reference lookup.

- [ ] **Search**
  - Implement a line-based grep subset using a bounded regex engine.
  - Evaluate PCRE2 only when a concrete command needs its extended syntax.

- [ ] **Transformations**
  - Port Sed and Gawk once locale, regex, stream, and numeric behavior pass probes.
  - Keep scripts constrained to documented features during the bootstrap.

- [ ] **Comparisons**
  - Implement unified diff output and patch application for package recipes.
  - Test rejected hunks and require consistent handling of paths and line endings.

- [ ] **File identification**
  - Evaluate File with a reduced, versioned magic database.
  - Bound reads and report unknown formats predictably.

- [ ] **Paging**
  - Port Less after the terminal test profile is ready.
  - Support redirected output and restore terminal settings after signals.

- [ ] **Editing**
  - Start with a small Rust editor or bring up a minimal Vim configuration.
  - Test saving, crash recovery, and operation over the serial terminal.

- [ ] **Reference pages**
  - Write Oscraft command and syscall manuals and generate offline HTML.
  - Evaluate Groff, Texinfo, and Man-DB for on-target rendering and indexing.

- [ ] **Localization**
  - Bring in Gettext only after encoding and message catalog policy are stable.
  - Keep deterministic test output under the C locale.

**LFS references** — Grep, Sed, Gawk, Diffutils, Patch, File, Less, Vim, Groff, Texinfo, and Man-DB.
**Exit gate** — A user can search source, apply a tested patch, and read local command documentation.

## 20. Libraries and language ecosystem ports

Expand package support in measured dependency order.

- [ ] **Parsers and storage**
  - Port Expat for XML consumers and SQLite for persistent application data.
  - Evaluate GDBM only where existing consumers require its file or API compatibility.

- [ ] **Foreign calls**
  - Port Libffi after calling conventions, executable mapping policy, and unwind support are defined.
  - Test scalar, aggregate, and variadic signatures against the SDK.

- [ ] **Arithmetic**
  - Use Bc as a small command port and evaluate GMP, MPFR, MPC, and mpdecimal as consumers appear.
  - Run known-answer tests for precision and rounding modes.

- [ ] **Python**
  - Bring up a reduced CPython build with the supported file, terminal, time, and socket modules.
  - Gate native extensions on stable dynamic loading or static module integration.

- [ ] **Python packaging**
  - Add Packaging, Wheel, Flit-Core, and Setuptools in dependency order.
  - Exercise offline package builds with reproducible wheels and explicit native dependencies.

- [ ] **Perl**
  - Evaluate an initial Perl build once process, regex, and filesystem features pass.
  - Run the portable test subset and document native extension gaps.

- [ ] **Build generators**
  - Evaluate Bison, Flex, Gperf, Autoconf, Automake, Libtool, and Meson against actual recipes.
  - Keep expensive generators host-side until a native build has a demonstrated need.

- [ ] **Port admission**
  - Record exercised features and unsupported interfaces in the package manifest.
  - Keep dependencies optional until another accepted package needs them.

**LFS references** — Expat, SQLite, GDBM, Libffi, Bc, Python, Perl, and their build dependencies.
**Exit gate** — A selected interpreter runs a packaged program and a database survives restart tests.

## 21. Dynamic loading and developer diagnostics

Add shared libraries as an explicit ABI extension after the static system ships.

- [ ] **Dynamic ELF**
  - Define the supported dynamic tags, relocations, and interpreter path.
  - Reject unsupported tags when they would alter correctness.

- [ ] **Library discovery**
  - Specify sysroot search paths, dependency identity, and handling of runpaths.
  - Restrict environment overrides during privileged execution.

- [ ] **Symbol resolution**
  - Define visibility, interposition, and deterministic dependency order.
  - Handle supported weak symbols and report missing dependencies before execution.

- [ ] **Thread-local storage**
  - Specify TLS layouts shared by compiler, loader, libc, and kernel thread startup.
  - Test initialization across both initial and newly spawned threads.

- [ ] **Memory permissions**
  - Apply relocations before tightening read-only segments.
  - Exercise page permission transitions and audit the executable mappings.

- [ ] **Diagnostics**
  - Add symbolization from build IDs and detached debugging files.
  - Support a documented unwind subset and handle incomplete stack information.

- [ ] **Tracing**
  - Export native process and syscall trace records under access control.
  - Correlate service logs, kernel events, and the exact image manifest.

- [ ] **Shared SDK**
  - Teach the compiler and linker to build PIC and supported shared objects.
  - Add an ABI compatibility report for SDK updates.

**LFS references** — Glibc runtime linker, Libelf from Elfutils, and the LFS debugging-symbol steps.
**Exit gate** — A dynamically linked fixture starts with validated library mappings and usable symbols.

## 22. Native build and compiler bootstrap

Build stage-one Oscraft tools on the guest and document the remaining seed chain.

- [ ] **Native tool binaries**
  - Build the assembler, linker, binary utilities, and C compiler for Oscraft.
  - Exercise their normal CLI entry points from the guest shell.

- [ ] **Native build inputs**
  - Mount or install source and SDK packages from verified archives.
  - Run the build with network disabled and only declared inputs installed.

- [ ] **C stack rebuild**
  - Build C startup fixtures and early C ports using the native compiler.
  - Compare symbols, relocations, and program behavior with cross-built equivalents.

- [ ] **Rust host support**
  - Implement missing std and process features needed to host Rust development tools.
  - Track runtime and tooling requirements from actual native builds.

- [ ] **Rust compiler port**
  - Bring up an Oscraft-hosted rustc once the Rust standard library and backend prerequisites pass.
  - Use a reviewed upstream or borrowed LLVM backend during this milestone and document its provenance.

- [ ] **Compiler chain**
  - Record which seed produced each compiler and which compiler rebuilt each tool.
  - Compare clean rebuilds under the same seed and run conformance checks across different seeds.

- [ ] **Stage closure**
  - Build original Rust target tools with native rustc after the host port succeeds.
  - Keep a published cross-build rescue path for failures in later native stages.

- [ ] **Package build farm**
  - Run dependency-sorted builds in fresh guests with resource quotas.
  - Store package logs, hashes, tests, and tool provenance by build invocation.

**LFS references** — LFS cross-toolchain passes, temporary tools, and final build environment.
**Exit gate** — A guest rebuilds selected native components from source and verifies their output manifest.

## 23. Reliability, portability, and test coverage

Make milestone gates repeatable across supported systems.

- [ ] **Host unit tests**
  - Cover data structures, instruction encoders, ELF, archive, and config parsers.
  - Seed regression fixtures from confirmed failures.

- [ ] **Guest tests**
  - Run isolated smoke suites for syscalls, filesystems, services, and network I/O.
  - Use explicit timeouts and save serial logs for every failure.

- [ ] **Interactive tests**
  - Use an Expect-style transcript runner for shell, boot, and recovery prompts.
  - Match stable protocol markers instead of screen decoration.

- [ ] **Fault injection**
  - Simulate disk errors, lost network packets, memory exhaustion, and process exits.
  - Check both error reporting and cleanup of resources.

- [ ] **Concurrency tests**
  - Exercise simultaneous process exit, descriptor close, and wakeups.
  - Enable multicore guests after TLB and interrupt synchronization are verified.

- [ ] **Hardware coverage**
  - Publish the first physical x86-64 UEFI test machine and device inventory.
  - Keep VM and physical results labeled separately in release evidence.

- [ ] **Performance budgets**
  - Record boot time, memory footprint, syscall overhead, and storage throughput.
  - Compare builds against a checked-in baseline using the same VM configuration.

- [ ] **Maintenance cadence**
  - Review open defects and quarantine flaky tests with owners and tracked fixes.
  - Require deterministic coverage before a quarantined test returns to the release gate.

**LFS references** — DejaGNU, Expect, and the LFS test suite guidance.
**Exit gate** — Required test suites pass from a clean checkout and from the installed image.

## 24. Image release, recovery, and maintenance

Publish installable images with a tested recovery path and traceable inputs.

- [ ] **Image variants**
  - Publish a VM disk, UEFI installation image, and rescue image from one manifest.
  - Record partition geometry and user data locations for each variant.

- [ ] **Installation**
  - Build an installer with explicit target selection and preflight capacity checks.
  - Guard against choosing the active installation medium as the destination.

- [ ] **Firmware paths**
  - Verify removable fallback boot and optional registered boot entries.
  - Exercise systems that clear NVRAM between boots.

- [ ] **Upgrade paths**
  - Define which ABI and package state transitions are supported.
  - Run migration and rollback tests from each supported predecessor.

- [ ] **Release evidence**
  - Publish checksums, signatures, SBOM, package licenses, and source revisions.
  - Archive build logs and reproduce release images with a clean seed environment.

- [ ] **Recovery**
  - Provide offline mounts, log inspection, filesystem checks, and slot selection.
  - Practice failed init, corrupt configuration, and interrupted image update recovery.

- [ ] **Support matrix**
  - Document the required firmware, CPU features, devices, and known limitations.
  - Set maintenance expectations for security fixes and dependency refreshes.

- [ ] **Release sign-off**
  - Require successful boot, login, I/O, toolchain, update, and shutdown checks.
  - Compare package manifests and link maps with the project bootstrap policy.

**LFS references** — LFS bootable system, cleanup, reboot, and package management.
**Exit gate** — A fresh installation and a previous-release upgrade pass the acceptance suite.

## 25. Milestone sequencing and completion

Turn the architecture into ordered, reviewable releases with explicit evidence.

- [ ] **M0 build**
  - Complete repository setup and pin the stage-zero host tools.
  - Archive the initial build manifest and emulator launch logs.

- [ ] **M1 boot**
  - Ship the original loader and kernel entry path in a bootable VM image.
  - Demonstrate a versioned handoff, exception reporting, and controlled shutdown.

- [ ] **M2 userspace**
  - Ship isolated static processes, a RAM filesystem, and a serial shell.
  - Demonstrate launch, file I/O, pipeline execution, and reaping.

- [ ] **M3 original SDK**
  - Ship the original assembler, linker, binary utilities, C compiler, and libc.
  - Build boot components and a C userspace fixture with the appropriate original tools.

- [ ] **M4 system services**
  - Ship persistent storage, supervision, user sessions, and the package manager.
  - Demonstrate interruption recovery and a supervised service restart.

- [ ] **M5 networked system**
  - Ship the network and selected upstream ports needed for the release profile.
  - Demonstrate verified package retrieval and an offline rollback.

- [ ] **M6 native development**
  - Ship native development binaries and reproducible source packages.
  - Demonstrate a guest rebuild of tools and selected packages from pinned inputs.

- [ ] **Post-release**
  - Gate new architecture, GUI, and broader POSIX work on separate specifications.
  - Track feature adoption by package consumers and continue regression coverage.

**LFS references** — LFS staged build, dependency appendix, and final reboot.
**Exit gate** — Every shipping claim has an artifact, a reproducible test, and a source revision.

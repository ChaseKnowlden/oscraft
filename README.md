# oscraft

## LFS Linux API headers

The standalone `lfs-linux-headers` command implements [LFS systemd §5.4](https://www.linuxfromscratch.org/lfs/view/systemd/chapter05/linux-headers.html) for an x86-64 LFS sysroot. It is a host-side tool and is independent of the native Oscraft build.

On an LFS build host with Cargo, GNU Make, and the kernel's host build prerequisites, run the command with an unpacked Linux source tree and an existing LFS root directory.

```sh
cargo run -- /path/to/linux-source "$LFS"
```

Use a source tree dedicated to this operation. The command runs the kernel's `mrproper` and `headers` targets in place, removes generated files other than headers from the export tree, and merges the resulting directories into `$LFS/usr/include`.

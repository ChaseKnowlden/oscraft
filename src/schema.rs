macro_rules! boot_abi {
    ($define:ident) => {
        $define! {
            const BOOT_ABI_REVISION: u32 = 1;
            const MEMORY_RESERVED: u32 = 0;
            const MEMORY_USABLE: u32 = 1;
            const MEMORY_LOADER: u32 = 2;
            const PIXEL_RGBX8888: u32 = 1;
            const PIXEL_BGRX8888: u32 = 2;

            struct BootHandoff, oscraft_boot_handoff {
                size: u32,
                revision: u32,
                memory_map_address: u64,
                memory_map_count: u32,
                memory_map_entry_size: u32,
                framebuffer_address: u64,
                acpi_rsdp_address: u64,
                initramfs_address: u64,
                initramfs_size: u64,
            }

            struct MemoryRegion, oscraft_memory_region {
                physical_start: u64,
                byte_length: u64,
                kind: u32,
                reserved: u32,
            }

            struct Framebuffer, oscraft_framebuffer {
                physical_start: u64,
                byte_length: u64,
                width: u32,
                height: u32,
                stride_bytes: u32,
                pixel_format: u32,
            }

        }
    };
}

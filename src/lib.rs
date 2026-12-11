#![no_std]

#[macro_use]
mod schema;

macro_rules! define_rust {
    ($(const $constant:ident: $constant_ty:ident = $value:literal;)*
     $(struct $name:ident, $c_name:ident { $($field:ident: $ty:ident,)* })*) => {
        $(pub const $constant: $constant_ty = $value;)*
        $(
            #[repr(C, align(8))]
            #[derive(Clone, Copy, Debug)]
            pub struct $name {
                $(pub $field: $ty,)*
            }
        )*
    };
}

boot_abi!(define_rust);

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:59:43.664025
+ Revised: 	2026/12/23 14:59:43.664025
*/

//! Names kept in the log: an enum whose variants are listed once, with one more for what a person makes.

/// An enum of names the app knows, then `Own` for one of the person's own. `ALL` holds the known ones in order, and
/// `index` a name's place there: the texts hold a word for each, in that order.
macro_rules! listed {
    ($(#[$enum_meta:meta])* pub enum $name:ident { $($(#[$meta:meta])* $variant:ident,)+ }) => {
        $(#[$enum_meta])*
        pub enum $name {
            $($(#[$meta])* $variant,)+
            /// One the person made, by its number.
            Own(u64),
        }

        impl $name {
            /// The ones the app knows, in order.
            pub const ALL: &[Self] = &[$(Self::$variant,)+];

            /// The place in [`Self::ALL`]; `None` for one of the person's own.
            #[must_use]
            pub fn index(self) -> Option<usize> {
                Self::ALL.iter().position(|&known| known == self)
            }
        }
    };
}

pub(crate) use listed;


/// Force `T` to be aligned to 1 byte.
#[repr(C, align(1))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align1<T>(pub T);

/// Force `T` to be aligned to 2 bytes.
#[repr(C, align(2))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align2<T>(pub T);

/// Force `T` to be aligned to 4 bytes.
#[repr(C, align(4))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align4<T>(pub T);

/// Force `T` to be aligned to 8 bytes.
#[repr(C, align(8))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align8<T>(pub T);

/// Force `T` to be aligned to 16 bytes.
#[repr(C, align(16))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align16<T>(pub T);

/// Force `T` to be aligned to 32 bytes.
#[repr(C, align(32))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align32<T>(pub T);

/// Force `T` to be aligned to 64 bytes.
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align64<T>(pub T);

/// Force `T` to be aligned to 128 bytes.
#[repr(C, align(128))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align128<T>(pub T);

/// Force `T` to be aligned to 256 bytes.
#[repr(C, align(256))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Align256<T>(pub T);
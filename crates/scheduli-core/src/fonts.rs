//! Single source of truth for bundled Google Fonts Poppins TTFs shared across web & mobile.

pub const POPPINS_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/Poppins-Regular.ttf");
pub const POPPINS_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/Poppins-Medium.ttf");
pub const POPPINS_SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/Poppins-SemiBold.ttf");
pub const POPPINS_BOLD: &[u8] = include_bytes!("../../../assets/fonts/Poppins-Bold.ttf");

pub const ALL_POPPINS_WEIGHTS: [&[u8]; 4] = [
    POPPINS_REGULAR,
    POPPINS_MEDIUM,
    POPPINS_SEMIBOLD,
    POPPINS_BOLD,
];

use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can block any number of creatures." (CR 509.1b): a block allowance with no limit.
pub static CARD: CardDef = CardDef {
    abilities: &[block_allowance(u32::MAX, "This creature can block any number of creatures.")],
    ..oracle::WALL_OF_GLARE
};

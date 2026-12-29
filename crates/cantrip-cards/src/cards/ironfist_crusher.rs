use cantrip_api::*;
use cantrip_mechanics::{combat, morph};
use cantrip_oracle as oracle;

/// "This creature can block any number of creatures" (CR 509.1a): a `block_capacities` rule of its own. Morph {3}{W} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{W}")), "Morph {3}{W}")],
    block_capacities: &[combat::can_block_any_number],
    ..oracle::IRONFIST_CRUSHER
};

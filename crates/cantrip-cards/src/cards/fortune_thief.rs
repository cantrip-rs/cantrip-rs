use cantrip_api::*;
use cantrip_mechanics::{morph, replacements};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{R}{R}")), "Morph {R}{R}")],
    replacements: &[replacements::DAMAGE_CANT_REDUCE_YOUR_LIFE_BELOW_1],
    ..oracle::FORTUNE_THIEF
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Essence Extraction deals 3 damage to target creature and you gain 3 life": the damage and the life come from one
/// resolution (CR 120.3, 119.1), and the spell does not resolve at all if its only target is illegal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    ..oracle::ESSENCE_EXTRACTION
};

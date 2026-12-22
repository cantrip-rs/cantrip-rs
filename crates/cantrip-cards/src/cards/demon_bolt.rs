use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Demon Bolt deals 4 damage to target creature or planeswalker." (CR 120.3). Foretell {R} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effects::damage_first_target::<4>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{R}")),
    ..oracle::DEMON_BOLT
};

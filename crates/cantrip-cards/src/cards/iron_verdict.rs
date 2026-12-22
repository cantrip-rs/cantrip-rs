use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Iron Verdict deals 5 damage to target tapped creature." (CR 120.3). Foretell {W} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], effects::damage_first_target::<5>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{W}")),
    ..oracle::IRON_VERDICT
};

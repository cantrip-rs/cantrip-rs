use cantrip_api::*;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Poison the Well deals 2 damage to that land's controller." (CR 608.2h)
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], lands::destroy_target_then_damage_its_controller::<2>),
    ..oracle::POISON_THE_WELL
};

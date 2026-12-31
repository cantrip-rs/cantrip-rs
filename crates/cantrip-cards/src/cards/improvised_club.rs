use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice an artifact or creature." (CR 118.8, 601.2h) "Improvised Club deals 4
/// damage to any target."
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<4>),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact_or_creature)),
    ..oracle::IMPROVISED_CLUB
};

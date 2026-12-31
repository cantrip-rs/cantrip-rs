use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 601.2f-h): exactly one, paid as it is cast, so
/// without one it can't be cast. "Reckless Abandon deals 4 damage to any target." (CR 120.3).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<4>),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::RECKLESS_ABANDON
};

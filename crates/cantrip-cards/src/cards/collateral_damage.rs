use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<3>),
    // "As an additional cost to cast this spell, sacrifice a creature" (CR 118.8, 601.2b).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::COLLATERAL_DAMAGE
};

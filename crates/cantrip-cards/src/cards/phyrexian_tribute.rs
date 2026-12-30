use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], effects::destroy_first_target),
    // "As an additional cost to cast this spell, sacrifice two creatures" (CR 118.8).
    additional_cost: Some(Cost::sacrifice(2, targets::filters::creature)),
    ..oracle::PHYREXIAN_TRIBUTE
};

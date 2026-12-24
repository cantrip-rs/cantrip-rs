use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, exile a creature card from your graveyard" (CR 601.2h).
    additional_cost: Some(exile_from_graveyard_of(1, targets::filters::creature)),
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<-3, -3>),
    ..oracle::WEIGH_DOWN
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, exile X creature cards from your graveyard": X is announced with the
    // additional cost (CR 601.2b), and the target gets -X/-X (CR 107.3a).
    additional_cost: Some(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, targets::filters::creature)),
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_x_times::<-1, -1>),
    ..oracle::CHILL_HAUNTING
};

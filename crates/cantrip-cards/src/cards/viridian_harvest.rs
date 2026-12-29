use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT),
    abilities: &[triggered(
        triggers::ATTACHED_PERMANENT_PUT_INTO_GRAVEYARD,
        effects::gain_life_amount::<6>,
        "When enchanted artifact is put into a graveyard, you gain 6 life.",
    )],
    ..oracle::VIRIDIAN_HARVEST
};

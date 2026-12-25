use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BLOCKS,
        effects::may_draw_a_card,
        "Whenever this creature blocks, you may draw a card.",
    )],
    ..oracle::PSYCHIC_MEMBRANE
};

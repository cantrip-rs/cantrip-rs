use cantrip_api::*;
use cantrip_mechanics::{effects, rampage};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        effects::may_draw_a_card,
        "Whenever this creature becomes blocked, you may draw a card.",
    )],
    ..oracle::CHAMBERED_NAUTILUS
};

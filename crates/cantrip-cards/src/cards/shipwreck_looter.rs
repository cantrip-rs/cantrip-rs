use cantrip_api::*;
use cantrip_mechanics::{effects, raid};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[raid::enters(
        effects::may_draw_then_discard,
        "Raid \u{2014} When this creature enters, if you attacked this turn, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::SHIPWRECK_LOOTER
};

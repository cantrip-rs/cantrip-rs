use cantrip_api::*;
use cantrip_mechanics::{effects, flashback};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::discard_hand_then_draw_that_many::<0>),
    ways: &[flashback::way(cost("{5}{R}"), "Flashback {5}{R}")],
    ..oracle::SHATTERED_PERCEPTION
};

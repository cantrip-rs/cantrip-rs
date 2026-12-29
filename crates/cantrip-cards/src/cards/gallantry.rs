use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::BLOCKING_CREATURE], effects::target_creature_gets_then_draw_a_card::<4, 4>),
    ..oracle::GALLANTRY
};

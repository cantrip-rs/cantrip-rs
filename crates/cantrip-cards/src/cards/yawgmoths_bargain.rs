use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(1), effects::draw_a_card, "Pay 1 life: Draw a card.")],
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    ..oracle::YAWGMOTHS_BARGAIN
};

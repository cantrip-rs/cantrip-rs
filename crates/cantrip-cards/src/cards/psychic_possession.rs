use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::OPPONENT),
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    abilities: &[triggered(triggers::ENCHANTED_PLAYER_DRAWS_A_CARD, effects::may_draw_a_card, "Whenever enchanted opponent draws a card, you may draw a card.")],
    ..oracle::PSYCHIC_POSSESSION
};

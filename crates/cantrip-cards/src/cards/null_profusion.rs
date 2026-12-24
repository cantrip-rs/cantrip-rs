use cantrip_api::*;
use cantrip_mechanics::{effects, statics::skip_your_draw_step, triggers::YOU_PLAY_A_CARD};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOU_PLAY_A_CARD, |g, item| effects::draw(g, item, 1), "Whenever you play a card, draw a card.")],
    play_rules: &[PlayRule::MaximumHandSize(Some(2))],
    skip_steps: &[SkipStep { applies: skip_your_draw_step, step: Step::Draw }],
    ..oracle::NULL_PROFUSION
};

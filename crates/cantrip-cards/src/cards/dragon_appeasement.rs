use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    abilities: &[triggered(triggers::YOU_SACRIFICE_A_CREATURE, effects::may_draw_a_card, "Whenever you sacrifice a creature, you may draw a card.")],
    ..oracle::DRAGON_APPEASEMENT
};

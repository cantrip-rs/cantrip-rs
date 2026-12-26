use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    abilities: &[triggered(
        triggers::YOU_PLAY_A_LAND_OR_CAST_A_SPELL,
        effects::draw_a_card_and_lose_1_life,
        "Whenever you play a land or cast a spell, you draw a card and you lose 1 life.",
    )],
    ..oracle::INFERNAL_SOVEREIGN
};

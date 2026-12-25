use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn" (CR 305.1,
    // 514.2): both cards leave together, and each that reached exile may be played until the cleanup step of this turn.
    abilities: &[triggered(
        YOUR_UPKEEP,
        library::exile_top_two_play_this_turn,
        "At the beginning of your upkeep, exile the top two cards of your library. You may play those cards this turn.",
    )],
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    ..oracle::WILD_WASTELAND
};

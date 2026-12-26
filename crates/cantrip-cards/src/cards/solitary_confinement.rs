use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_this_unless_you_discard_a_card,
        "At the beginning of your upkeep, sacrifice this enchantment unless you discard a card.",
    )],
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    player_keywords: &[statics::YOU_HAVE_SHROUD],
    preventions: &[prevention::ALL_DAMAGE_TO_YOU],
    ..oracle::SOLITARY_CONFINEMENT
};

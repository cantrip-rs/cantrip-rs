use cantrip_api::*;
use cantrip_mechanics::{effects, raid, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::may_draw_then_discard,
        "Raid \u{2014} At the beginning of your end step, if you attacked this turn, you may draw a card. If you do, discard a card.",
    )
    .condition(raid::you_attacked_this_turn)],
    ..oracle::MARAUDING_LOOTER
};

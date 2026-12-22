use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Morbid — When this creature enters, if a creature died this turn, investigate." (CR 603.4, 700.4, 701.16a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| tokens::investigate(g, item.controller),
        "Morbid — When this creature enters, if a creature died this turn, investigate. (Create a Clue token. It's an artifact with \"{2}, Sacrifice this token: Draw a card.\")",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::FUNNEL_WEB_RECLUSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];

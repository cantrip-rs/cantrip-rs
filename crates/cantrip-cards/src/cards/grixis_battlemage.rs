use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(TAP), effects::loot, "{U}, {T}: Draw a card, then discard a card."),
        ability(cost("{R}").and(TAP), effects::first_target_cant_block_this_turn, "{R}, {T}: Target creature can't block this turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::GRIXIS_BATTLEMAGE
};

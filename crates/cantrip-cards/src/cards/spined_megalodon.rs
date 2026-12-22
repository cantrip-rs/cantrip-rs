use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Hexproof (This creature can't be the target of spells or abilities your opponents control.)",
    ],
    abilities: &[
        triggered(THIS_ATTACKS, |g, item| effects::scry(g, item, 1), "Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
    ],
    ..oracle::SPINED_MEGALODON
};

use cantrip_api::*;
use cantrip_mechanics::triggers::NONCREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(NONCREATURE_SPELL_YOU_CAST, |g, item| cantrip_mechanics::effects::surveil(g, item, 1), "Whenever you cast a noncreature spell, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"),
    ],
    ..oracle::CRUEL_WITNESS
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Menace (This creature can't be blocked except by two or more creatures.)",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::this_connives, "When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)"),
    ],
    ..oracle::REVEL_RUINER
};

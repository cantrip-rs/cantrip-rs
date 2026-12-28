use cantrip_api::*;
use cantrip_mechanics::triggers::PLUS_ONE_COUNTERS_PUT_ON_THIS;
use cantrip_mechanics::{adapt, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{U}"), adapt::adapt_this::<1>, "{1}{U}: Adapt 1."),
        triggered(PLUS_ONE_COUNTERS_PUT_ON_THIS, effects::loot, "Whenever one or more +1/+1 counters are put on this creature, draw a card, then discard a card."),
    ],
    ..oracle::BENTHIC_BIOMANCER
};

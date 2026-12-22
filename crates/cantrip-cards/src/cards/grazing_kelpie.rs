use cantrip_api::*;
use cantrip_mechanics::{library, persist, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G/U}").and(SACRIFICE_THIS), library::put_first_target_on_the_bottom, "{G/U}, Sacrifice this creature: Put target card from a graveyard on the bottom of its owner's library.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::GRAZING_KELPIE
};

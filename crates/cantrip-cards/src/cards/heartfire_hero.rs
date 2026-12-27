use cantrip_api::*;
use cantrip_mechanics::effects::{plus_one_counter_on_this, this_deals_its_power_to_each_opponent};
use cantrip_mechanics::triggers::{THIS_DIES, VALIANT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            VALIANT,
            plus_one_counter_on_this,
            "Valiant \u{2014} Whenever this creature becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on it.",
        ),
        triggered(THIS_DIES, this_deals_its_power_to_each_opponent, "When this creature dies, it deals damage equal to its power to each opponent."),
    ],
    ..oracle::HEARTFIRE_HERO
};

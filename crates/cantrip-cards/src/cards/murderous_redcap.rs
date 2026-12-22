use cantrip_api::*;
use cantrip_mechanics::{effects, persist, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::this_deals_damage_equal_to_its_power_to_first_target,
            "When this creature enters, it deals damage equal to its power to any target.",
        )
        .targets(&[targets::ANY]),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::MURDEROUS_REDCAP
};

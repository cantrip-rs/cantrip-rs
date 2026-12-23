use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::plus_one_counter_on_this_then_it_deals_its_power_to_first_target,
        "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. Then this creature deals damage equal to its power to target opponent.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::CALDERA_PYREMAW
};

use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_THIRD_SPELL,
        effects::plus_one_counter_on_this_then_it_deals_its_power_to_first_target,
        "Whenever you cast your third spell each turn, put a +1/+1 counter on Captain Ripley Vance, then it deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CAPTAIN_RIPLEY_VANCE
};

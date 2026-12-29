use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::plus_one_counter_on_this,
        "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ELECTROSTATIC_INFANTRY
};

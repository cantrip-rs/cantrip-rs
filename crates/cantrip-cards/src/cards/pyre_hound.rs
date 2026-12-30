use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::INSTANT_OR_SORCERY_YOU_CAST};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature." (CR 603.2, 122.1): one for each such
/// spell you cast, copies excluded.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        effects::plus_one_counter_on_this,
        "Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature.",
    )],
    ..oracle::PYRE_HOUND
};

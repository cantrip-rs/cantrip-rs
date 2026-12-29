use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to three target creatures." (CR 122.1a, 601.2c): zero to three targets, each still legal as
/// it resolves gets its counter (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 3)], effects::plus_one_counter_on_each_target),
    ..oracle::REAP_WHAT_IS_SOWN
};

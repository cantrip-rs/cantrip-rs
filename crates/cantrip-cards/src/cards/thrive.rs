use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of X target creatures." (CR 107.3, 601.2b-c): X is announced with the cost and the X targets are
/// chosen after it, so the spell has exactly X creature targets; each still legal as it resolves gets its counter (CR 608.2b).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], effects::plus_one_counter_on_each_target),
    ..oracle::THRIVE
};

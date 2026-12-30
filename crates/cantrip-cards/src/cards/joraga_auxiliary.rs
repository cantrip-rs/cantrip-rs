use cantrip_api::*;
use cantrip_mechanics::{support, targets};
use cantrip_oracle as oracle;

/// "{4}{G}{W}: Support 2" (CR 701.41a): a +1/+1 counter on each of up to two target creatures other than Joraga Auxiliary, the
/// targets chosen as the ability goes on the stack (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{G}{W}"), support::support, "{4}{G}{W}: Support 2. (Put a +1/+1 counter on each of up to two other target creatures.)")
        .targets(&[targets::OTHER_CREATURE.between(0, 2)])],
    ..oracle::JORAGA_AUXILIARY
};

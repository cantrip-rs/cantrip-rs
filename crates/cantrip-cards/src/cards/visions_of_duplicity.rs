use cantrip_api::*;
use cantrip_mechanics::{commander, exchange, flashback, targets::CREATURE_YOU_DONT_CONTROL};
use cantrip_oracle as oracle;

/// "Exchange control of two target creatures you don't control" (CR 701.12a-b): an exchange between two other players.
pub static CARD: CardDef = CardDef {
    spell: spell(&[CREATURE_YOU_DONT_CONTROL.between(2, 2)], exchange::control_of_two_targets),
    ways: &[flashback::way(cost("{8}{U}{U}"), "Flashback {8}{U}{U}").cost_change(commander::less_by_your_greatest_commander)],
    ..oracle::VISIONS_OF_DUPLICITY
};

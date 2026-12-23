use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{U}, Sacrifice this creature: Counter target spell unless its controller pays {2}." (CR 602.2, 701.21a, 118.12): the {U} and the
/// sacrifice are the cost, paid before the spell's controller is asked.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}").and(SACRIFICE_THIS), effects::counter_first_target_unless_pays::<2>, "{U}, Sacrifice this creature: Counter target spell unless its controller pays {2}.")
        .targets(&[targets::SPELL])],
    ..oracle::WIZARD_REPLICA
};

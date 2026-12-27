use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Volley of Boulders deals 6 damage divided as you choose among any number of targets." (CR 601.2d).
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ANY.between(0, TargetSpec::ANY_NUMBER)],
        effects::damage_divided_among_targets,
    ),
    divide: Some(Divide { total: 6, reads: None }),
    ways: &[flashback::way(cost("{R}{R}{R}{R}{R}{R}"), "Flashback {R}{R}{R}{R}{R}{R}")],
    ..oracle::VOLLEY_OF_BOULDERS
};

use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacks you, its controller loses 1 life." Each attacking creature is its own trigger; an attack on a
/// planeswalker you control does not count (CR 508.1, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ATTACKS_YOU,
        effects::subjects_controller_loses_life::<1>,
        "Whenever a creature attacks you, its controller loses 1 life.",
    )],
    ..oracle::HISSING_MIASMA
};

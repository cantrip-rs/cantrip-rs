use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CREATURE_YOU_CONTROL_ENTERS, effects::you_get_energy::<1>, "Whenever a creature you control enters, you get {E} (an energy counter)."),
        ability(
            cost("{4}").and(TAP),
            effects::return_first_target_to_hand,
            "{4}, {T}: Return target creature you control to its owner's hand.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::DECOCTION_MODULE
};

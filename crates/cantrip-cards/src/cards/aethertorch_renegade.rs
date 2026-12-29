use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<4>, "When this creature enters, you get {E}{E}{E}{E} (four energy counters)."),
        ability(TAP.and(Cost::pay_energy(2)), effects::damage_first_target::<1>, "{T}, Pay {E}{E}: This creature deals 1 damage to target creature.")
            .targets(&[targets::CREATURE]),
        ability(
            TAP.and(Cost::pay_energy(8)),
            effects::damage_first_target::<6>,
            "{T}, Pay eight {E}: This creature deals 6 damage to target player or planeswalker.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::AETHERTORCH_RENEGADE
};

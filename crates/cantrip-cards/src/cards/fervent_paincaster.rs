use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
        ability(
            cost("{T}").and(EXERT),
            effects::damage_first_target::<1>,
            "{T}, Exert this creature: It deals 1 damage to target creature. (An exerted creature won't untap during your next untap step.)",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::FERVENT_PAINCASTER
};

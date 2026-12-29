use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." "{4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}{R}").and(TAP).and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::BLIGHTED_GORGE
};

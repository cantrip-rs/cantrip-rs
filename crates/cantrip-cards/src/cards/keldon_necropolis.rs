use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{4}{R}").and(TAP).and(sacrifice(1, filters::creature)),
            effects::damage_first_target::<2>,
            "{4}{R}, {T}, Sacrifice a creature: Keldon Necropolis deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::KELDON_NECROPOLIS
};

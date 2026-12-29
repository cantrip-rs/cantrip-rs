use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." "{4}, {T}, Sacrifice a land: Rath's Edge deals 1 damage to any target." (CR 118.3, 701.21a)
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP).and(sacrifice(1, targets::filters::land)), effects::damage_first_target::<1>, "{4}, {T}, Sacrifice a land: Rath's Edge deals 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::RATHS_EDGE
};

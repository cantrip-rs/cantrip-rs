use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}").and(TAP).and(sacrifice(1, targets::filters::land)),
            effects::destroy_first_target,
            "{3}, {T}, Sacrifice a land: Destroy target nonbasic land.",
        )
        .targets(&[targets::NONBASIC_LAND]),
    ],
    ..oracle::DUST_BOWL
};

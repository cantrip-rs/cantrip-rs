use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}").and(TAP).and(SACRIFICE_THIS), effects::destroy_first_target, "{4}, {T}, Sacrifice this land: Destroy target nonbasic land.")
            .targets(&[targets::NONBASIC_LAND]),
    ],
    ..oracle::ENCROACHING_WASTES
};

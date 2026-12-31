use cantrip_api::*;
use cantrip_mechanics::{effects, enlist, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        enlist::ENLIST,
        ability(cost("{1}").and(SACRIFICE_THIS), effects::destroy_first_target, "{1}, Sacrifice this creature: Destroy target artifact.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::YAVIMAYA_STEELCRUSHER
};

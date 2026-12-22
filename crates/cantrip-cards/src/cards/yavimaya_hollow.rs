use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{G}, {T}"), regenerate::target_effect, "{G}, {T}: Regenerate target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::YAVIMAYA_HOLLOW
};

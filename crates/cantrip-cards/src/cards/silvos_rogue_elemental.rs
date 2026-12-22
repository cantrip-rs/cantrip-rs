use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        ability(cost("{G}"), regenerate::this_effect, "{G}: Regenerate Silvos."),
    ],
    ..oracle::SILVOS_ROGUE_ELEMENTAL
};

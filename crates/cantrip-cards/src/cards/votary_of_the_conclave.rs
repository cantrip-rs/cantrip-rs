use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), regenerate::this_effect, "{2}{G}: Regenerate this creature."),
    ],
    ..oracle::VOTARY_OF_THE_CONCLAVE
};

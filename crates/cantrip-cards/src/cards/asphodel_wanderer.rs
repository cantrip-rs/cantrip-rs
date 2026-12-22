use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
    ],
    ..oracle::ASPHODEL_WANDERER
};

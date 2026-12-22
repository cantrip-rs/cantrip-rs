use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_BECOMES_TAPPED, |g, item| effects::scry(g, item, 1), "Whenever this creature becomes tapped, scry 1."),
    ],
    ..oracle::MOONFOLK_PUZZLEMAKER
};

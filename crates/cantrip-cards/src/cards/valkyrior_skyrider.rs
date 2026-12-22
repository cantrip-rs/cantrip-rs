use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying (This creature can't be blocked except by creatures with flying or reach.)",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::gain_life(g, item, 4), "When this creature enters, you gain 4 life."),
    ],
    ..oracle::VALKYRIOR_SKYRIDER
};

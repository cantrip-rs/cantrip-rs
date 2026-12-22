use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::CREATURE_YOU_CONTROL_ENTERS, |g, item| effects::gain_life(g, item, 1), "Whenever a creature you control enters, you gain 1 life."),
    ],
    ..oracle::AJANIS_WELCOME
};

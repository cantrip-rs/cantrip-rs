use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::scry(g, item, 1), "When this creature enters, scry 1."),
    ],
    ..oracle::GREY_HAVENS_NAVIGATOR
};

use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, draw a card." (CR 603.2, 121.1). Foretell {1}{G} (CR 702.143a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this creature enters, draw a card."),
        foretell::ABILITY,
    ],
    foretell: Some(mana("{1}{G}")),
    ..oracle::SARULFS_PACKMATE
};

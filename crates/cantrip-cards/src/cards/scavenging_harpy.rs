use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::exile_first_target, "When this creature enters, exile target card from an opponent's graveyard.")
            .targets(&[targets::CARD_IN_AN_OPPONENTS_GRAVEYARD]),
    ],
    ..oracle::SCAVENGING_HARPY
};

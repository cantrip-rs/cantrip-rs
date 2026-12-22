use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        triggers::THIS_ENTERS,
        effects::exile_first_target,
        "When this creature enters, exile up to one target card from a graveyard.",
    )
    .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()]),
    ],
    ..oracle::SOUL_GUIDE_GRYFF
};

use cantrip_api::*;
use cantrip_mechanics::effects::each_opponent_discards_a_card;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_ENTERS, each_opponent_discards_a_card, "When this creature enters, each opponent discards a card."),
    ],
    ..oracle::LILIANAS_SPECTER
};

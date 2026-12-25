use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The artifact returned to pay is in its owner's hand as the ability resolves, so its controller may put that same card (the
    // ruling, 2020-08-07).
    abilities: &[ability(
        cost("{U}, {T}").and(Cost::return_to_hand(1, targets::filters::artifact)),
        hand::may_put_an_artifact_card_onto_battlefield,
        "{U}, {T}, Return an artifact you control to its owner's hand: You may put an artifact card from your hand onto the battlefield.",
    )],
    ..oracle::MASTER_TRANSMUTER
};

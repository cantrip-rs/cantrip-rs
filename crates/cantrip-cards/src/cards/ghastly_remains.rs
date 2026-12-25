use cantrip_api::*;
use cantrip_mechanics::{amplify, effects, graveyards, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(amplify::enters::<1>),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::may_pay_to_return_this_to_hand(g, item, cost("{B}{B}{B}")),
        "At the beginning of your upkeep, if this card is in your graveyard, you may pay {B}{B}{B}. If you do, return it to your hand.",
    )
    .condition(graveyards::this_card_is_in_your_graveyard)
    // It is about this card in the graveyard, and returns it from there (CR 113.6b, 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::GHASTLY_REMAINS
};

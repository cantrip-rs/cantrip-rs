use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        |g, item| effects::may_pay_to_return_first_target_to_hand(g, item, cost("{2}{G}")),
        "At the beginning of your upkeep, if this creature is in your graveyard, you may pay {2}{G}. If you do, return target creature card from your graveyard to your hand.",
    )
    .condition(graveyards::this_card_is_in_your_graveyard)
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
    // It is about this card in the graveyard, and works only from there (CR 113.6b, 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::GENESIS
};

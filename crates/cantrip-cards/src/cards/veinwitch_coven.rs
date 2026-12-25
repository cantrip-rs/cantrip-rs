use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_GAIN_LIFE,
        |g, item| effects::may_pay_to_return_first_target_to_hand(g, item, cost("{B}")),
        "Whenever you gain life, you may pay {B}. If you do, return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::VEINWITCH_COVEN
};

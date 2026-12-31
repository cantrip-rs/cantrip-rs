use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_ANOTHER_PERMANENT,
        |g, item| effects::may_pay_to_deal_two_damage_to_first_target(g, item, cost("{2}")),
        "Whenever you sacrifice another permanent, you may pay {2}. If you do, this enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::FURNACE_CELEBRATION
};

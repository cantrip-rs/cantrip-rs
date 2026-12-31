use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_CYCLES_A_CARD,
        |g, item| effects::may_pay_to_deal_two_damage_to_first_target(g, item, cost("{1}")),
        "Whenever a player cycles a card, you may pay {1}. If you do, this enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::LIGHTNING_RIFT
};

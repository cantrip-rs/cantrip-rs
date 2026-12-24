use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, target player draws a card" (CR 120.2, 603.2, 115.1): any damage to an
/// opponent, combat or not, and the target, any player, is chosen as the trigger goes on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
        |g, item| Ok(effects::target_player_draws(g, item, 0, 1)),
        "Whenever this creature deals damage to an opponent, target player draws a card.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SALTWATER_STALWART
};

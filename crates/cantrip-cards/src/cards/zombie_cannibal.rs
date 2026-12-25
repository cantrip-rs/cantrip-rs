use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::may_exile_first_target,
        "Whenever this creature deals combat damage to a player, you may exile target card from that player's graveyard.",
    )
    .targets(&[target(targets::card_in_that_players_graveyard)])],
    ..oracle::ZOMBIE_CANNIBAL
};

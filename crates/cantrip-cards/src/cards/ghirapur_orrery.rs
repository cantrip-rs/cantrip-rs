use cantrip_api::*;
use cantrip_mechanics::{active_player_has_no_cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

/// "Each player may play an additional land on each of their turns" (CR 305.2): every player's own, whoever controls it.
/// "At the beginning of each player's upkeep, if that player has no cards in hand, that player draws three cards." (CR 603.2, 603.4)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        effects::that_player_draws::<3>,
        "At the beginning of each player's upkeep, if that player has no cards in hand, that player draws three cards.",
    )
    .condition(active_player_has_no_cards_in_hand)],
    play_rules: &[PlayRule::PlayersExtraLandPlays(1)],
    ..oracle::GHIRAPUR_ORRERY
};

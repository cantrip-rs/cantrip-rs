use cantrip_api::*;
use cantrip_mechanics::{domain, effects, triggers};
use cantrip_oracle as oracle;

/// "if there are four or more basic land types among lands that player controls": an intervening "if" about the player whose upkeep
/// it is, asked as the upkeep begins and again as the ability resolves (CR 603.4, 305.6).
fn active_player_has_four_types(q: &dyn Query, _: &Asker) -> bool {
    domain::count(q, q.state().turn.active) >= 4
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        |g, item| effects::damage_that_player(g, item, 3),
        "At the beginning of each player's upkeep, if there are four or more basic land types among lands that player controls, this artifact deals 3 damage to that player.",
    )
    .condition(active_player_has_four_types)],
    ..oracle::MASK_OF_INTOLERANCE
};

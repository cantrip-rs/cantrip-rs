use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's draw step, that player draws an additional card." (CR 504.1, 603.2) and
/// "Whenever an opponent draws a card, Nekusar deals 1 damage to that player." (CR 120.3, 603.2): the second
/// triggers for every card an opponent draws, the additional one and the turn's own included.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::STEP_BEGAN, triggers::each_players_draw_step),
            effects::that_player_draws_an_additional_card,
            "At the beginning of each player's draw step, that player draws an additional card.",
        ),
        triggered(
            triggers::AN_OPPONENT_DRAWS_A_CARD,
            |g, item| effects::damage_that_player(g, item, 1),
            "Whenever an opponent draws a card, Nekusar deals 1 damage to that player.",
        ),
    ],
    ..oracle::NEKUSAR_THE_MINDRAZER
};

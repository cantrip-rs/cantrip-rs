use cantrip_api::*;
use cantrip_mechanics::triggers::{self, creature_you_control_deals_combat_damage_to_player};
use cantrip_mechanics::{artifacts_you_control, effects, tokens};
use cantrip_oracle as oracle;

/// "If you control thirty or more artifacts" (CR 603.4): the intervening "if" of Treasure Hunter, asked as the upkeep begins and again
/// as the ability resolves. The artifacts are counted as they are then.
fn you_control_thirty_or_more_artifacts(q: &dyn Query, asker: &Asker) -> bool {
    artifacts_you_control(q, asker.controller) >= 30
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever one or more creatures you control deal combat damage to a player" (CR 603.2c): one Treasure for each player the
        // batch of combat damage hit.
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
            tokens::create_a_treasure,
            "Whenever one or more creatures you control deal combat damage to a player, create a Treasure token.",
        )
        .sums_per_subject(),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_win_the_game,
            "Treasure Hunter \u{2014} At the beginning of your upkeep, if you control thirty or more artifacts, you win the game.",
        )
        .condition(you_control_thirty_or_more_artifacts),
    ],
    ..oracle::KNUCKLES_THE_ECHIDNA
};

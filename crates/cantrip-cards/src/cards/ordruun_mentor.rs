use cantrip_api::*;
use cantrip_mechanics::{effects, mentor, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature that's attacking that player" (CR 115.1, 508.1b): the player the ability is about, whoever controls the
/// creature. One attacking a planeswalker that player controls, or a battle, is not attacking the player.
fn creature_attacking_that_player(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.state().attackers.iter().any(|a| a.id == id && a.target == q.event_subject()))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        triggered(
            triggers::YOU_ATTACK_A_PLAYER,
            effects::first_target_gains_first_strike,
            "Whenever you attack a player, target creature that's attacking that player gains first strike until end of turn.",
        )
        .targets(&[target(creature_attacking_that_player)]),
    ],
    ..oracle::ORDRUUN_MENTOR
};

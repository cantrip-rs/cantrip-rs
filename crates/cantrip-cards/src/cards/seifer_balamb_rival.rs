use cantrip_api::*;
use cantrip_mechanics::{combat, effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacking one of your opponents becomes blocked by two or more creatures" (CR 509.3e): once for each attacker,
/// whoever controls it, when a block brings its blockers to two or more, and not when they were already (General Jarkeld exchanging two
/// blockers for two). Asked on the first creature that newly blocks it. One attacking a planeswalker or a battle is attacking no player.
/// The attacker is the subject.
fn attacker_becomes_blocked_by_two(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (Event::Blocks { blocker, attacker, attacker_was, .. } | Event::EnteredBlocking { blocker, attacker, attacker_was, .. }) = *event else { return None };
    let (before, now) = (attacker_was.blockers_before(q), q.creatures_blocking(attacker));
    let first = now.iter().find(|id| !before.contains(id));
    let becomes_two = before.len() < 2 && now.len() >= 2 && first == Some(&blocker);
    if becomes_two && combat::attacking_one_of_your_opponents(q.state(), asker.controller, attacker) {
        Fired::about(Target::Object(attacker))
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK_A_PLAYER,
            goad::goad_first_target,
            "Whenever you attack a player, goad target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)]),
        triggered(
            when_asked(EventMask::BLOCKS, attacker_becomes_blocked_by_two),
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "Whenever a creature attacking one of your opponents becomes blocked by two or more creatures, that attacking creature gains deathtouch until end of turn.",
        ),
    ],
    ..oracle::SEIFER_BALAMB_RIVAL
};

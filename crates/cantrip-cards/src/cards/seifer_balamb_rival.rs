use cantrip_api::*;
use cantrip_mechanics::{combat, effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature attacking one of your opponents becomes blocked by two or more creatures" (CR 509.3e): once for each attacker, on
/// the block that makes its second blocker, whoever controls the attacker. One attacking a planeswalker or a battle is attacking no
/// player. The attacker is the subject.
fn attacker_becomes_blocked_by_two(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Blocks { blocker, attacker, .. } = event else { return None };
    let second = q.state().blocks.iter().filter(|b| b.attacker == *attacker).nth(1)?.blocker;
    if second == *blocker && combat::attacking_one_of_your_opponents(q.state(), asker.controller, *attacker) {
        Fired::about(Target::Object(*attacker))
    } else {
        None
    }
}

/// "that attacking creature gains deathtouch until end of turn" (CR 611.2a, 702.2): the attacker the trigger is about.
fn attacker_gains_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, attacker, Keyword::Deathtouch);
    Ok(())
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
            attacker_gains_deathtouch,
            "Whenever a creature attacking one of your opponents becomes blocked by two or more creatures, that attacking creature gains deathtouch until end of turn.",
        ),
    ],
    ..oracle::SEIFER_BALAMB_RIVAL
};

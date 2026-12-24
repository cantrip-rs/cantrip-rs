use cantrip_api::*;
use cantrip_mechanics::{goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent attacks another one of your opponents" (CR 508.1m, 603.2): a creature controlled by one of this
/// ability's controller's opponents attacks a player who is another opponent of theirs. Once for each attacked opponent, from the
/// first creature of that attacking player declared against it (as `you_attack_a_player` counts for its controller). The
/// attacking player is about.
fn opponent_attacks_another_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender: Target::Player(defender), .. } = event else { return None };
    let attacking = q.controller(*attacker);
    let attacker_is_opponent = q.state().opponents(me.controller).any(|p| p == attacking);
    let defender_is_opponent = q.state().opponents(me.controller).any(|p| p == *defender);
    let first_of_that_player = q
        .state()
        .attackers
        .iter()
        .find(|a| a.target == Target::Player(*defender) && q.controller(a.id) == attacking)
        .is_some_and(|a| a.id == *attacker);
    if attacker_is_opponent && defender_is_opponent && *defender != attacking && first_of_that_player {
        Fired::about(Target::Player(attacking))
    } else {
        None
    }
}

/// "You and the attacking player each draw a card and lose 1 life" (CR 121.1, 119.3): both draw, then both lose life. The attacking
/// player is the subject.
fn you_and_attacking_player_draw_and_lose_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = [Target::Player(item.controller), item.subject].iter().filter_map(|t| t.player()).collect();
    for &player in &players {
        g.draw(player, 1);
    }
    for &player in &players {
        g.lose_life(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK_A_PLAYER,
            goad::tap_and_goad_targets,
            "Whenever you attack a player, tap target creature that player controls and goad it.",
        )
        .targets(&[target(targets::creature_that_player_controls)]),
        triggered(
            when_asked(EventMask::ATTACKS, opponent_attacks_another_opponent),
            you_and_attacking_player_draw_and_lose_1,
            "Whenever an opponent attacks another one of your opponents, you and the attacking player each draw a card and lose 1 life.",
        ),
    ],
    ..oracle::KARAZIKAR_THE_EYE_TYRANT
};

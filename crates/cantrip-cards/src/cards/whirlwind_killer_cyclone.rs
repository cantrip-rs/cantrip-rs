use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The first creature of the controller's that entered this turn and attacks `player` in the declaration, if there is one (CR 508.1).
/// "Entered this turn" is the history's zone change to the battlefield this turn (CR 400.7): a creature put onto the battlefield
/// attacking was never declared, so it is not in the attackers' list as declared (CR 508.4) and does not count.
fn first_entered_attacker_of(q: &dyn Query, me: &Asker, player: PlayerId) -> Option<ObjectId> {
    q.state()
        .attackers
        .iter()
        .find(|a| a.target == Target::Player(player) && q.controller(a.id) == me.controller && q.history().entered_this_turn(a.id))
        .map(|a| a.id)
}

/// "Whenever one or more creatures you control that entered this turn attack a player" (CR 508.1m, 603.2): once for each player
/// attacked, however many creatures attack that player, as with "you attack a player" (`triggers::you_attack_a_player`). The event
/// is the first such creature's declaration against that player; the subject is that player, so the target is a creature that
/// player controls (CR 115.1). A creature attacking a planeswalker or battle is not attacking a player (CR 508.1b).
fn you_attack_a_player_with_a_creature_that_entered_this_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(player), .. } if first_entered_attacker_of(q, me, *player) == Some(*attacker) => {
            Fired::about(Target::Player(*player))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_a_player_with_a_creature_that_entered_this_turn),
        effects::first_target_cant_block_this_turn,
        "Whenever one or more creatures you control that entered this turn attack a player, target creature that player controls can't block this turn.",
    )
    .targets(&[target(targets::creature_that_player_controls)])],
    ..oracle::WHIRLWIND_KILLER_CYCLONE
};

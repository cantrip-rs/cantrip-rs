use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "No opponent has more life than that player" (the ruling of 2022-06-10): none of the attacking creature's controller's
/// opponents still in the game, whoever else they are, has more life than the player attacked.
fn no_opponent_has_more_life(q: &dyn Query, you: PlayerId, attacked: PlayerId) -> bool {
    let state = q.state();
    let life = state.player(attacked).life;
    state.opponents(you).all(|other| state.player(other).life <= life)
}

/// "Whenever this creature attacks a player, if no opponent has more life than that player" (CR 508.1m, 603.4): a player,
/// not a planeswalker or battle; the "if" is asked as it triggers. That player is the subject.
fn attacks_a_player_no_opponent_outlives(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *attacker == me.source && no_opponent_has_more_life(q, me.controller, *p) => {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

/// "... this creature can't be blocked this turn." The "if" is asked again as the ability resolves (CR 603.4).
fn cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacked) = item.subject.player() else { return Ok(()) };
    if !no_opponent_has_more_life(g, item.controller, attacked) {
        return Ok(());
    }
    effects::this_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, attacks_a_player_no_opponent_outlives),
        cant_be_blocked_this_turn,
        "Whenever this creature attacks a player, if no opponent has more life than that player, this creature can't be blocked this turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever this creature attacks a player, if no opponent has more life than that player, this creature can't be blocked this turn.\"",
    )],
    ..oracle::SWORD_COAST_SAILOR
};

use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "... this creature can't be blocked this turn." The "if" is asked again as the ability resolves (CR 603.4).
fn cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacked) = item.subject.player() else { return Ok(()) };
    if !triggers::no_opponent_has_more_life(g, item.controller, attacked) {
        return Ok(());
    }
    effects::this_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_a_player_no_opponent_outlives),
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

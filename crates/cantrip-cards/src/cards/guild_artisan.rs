use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// Whether no opponent of `you` has more life than `player`: `you` and their own life are not compared (the 2022-06-10 ruling), and
/// `player`, an opponent too, never has more than themself.
fn no_opponent_has_more_life(q: &dyn Query, you: PlayerId, player: PlayerId) -> bool {
    let life = q.state().player(player).life;
    q.state().opponents(you).all(|opponent| q.state().player(opponent).life <= life)
}

/// "Whenever this creature attacks a player, if no opponent has more life than that player" (CR 508.3a, 603.4): not a planeswalker or a
/// battle. The condition is asked here, as `condition` doesn't know the player, and again as the ability resolves.
fn attacks_the_healthiest_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_attacks_defender(q, me.source, event)
        .filter(|fired| matches!(fired.subject, Target::Player(player) if no_opponent_has_more_life(q, me.controller, player)))
}

fn create_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if no_opponent_has_more_life(g, item.controller, player) {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false)?;
    }
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, attacks_the_healthiest_player),
        create_two_treasures,
        "Whenever this creature attacks a player, if no opponent has more life than that player, you create two Treasure tokens.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::commander_creatures_you_own,
        statics::grant_delayed_ability,
        "Commander creatures you own have \"Whenever this creature attacks a player, if no opponent has more life than that player, you create two Treasure tokens.\"",
    )],
    ..oracle::GUILD_ARTISAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

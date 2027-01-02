use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

fn create_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if triggers::no_opponent_has_more_life(g, item.controller, player) {
        tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false)?;
    }
    Ok(())
}

/// The ability is each commander's own, so "you" in it is the commander's controller.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::this_attacks_a_player_no_opponent_outlives),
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

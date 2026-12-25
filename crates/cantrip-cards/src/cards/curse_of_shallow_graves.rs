use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Zombie", "create a tapped 2/2 black Zombie?", "", "Create a Zombie", "Don't create one");

/// "Whenever a player attacks enchanted player with one or more creatures, that attacking player may create a tapped 2/2 black Zombie
/// creature token." (CR 508.1m, 603.2c, 111.1, 111.4, 110.5b, 608.2d): the attacking player (the trigger's subject, not the Curse's
/// controller) is asked as the ability resolves, and the token is theirs, entering tapped. The trigger is batched per attacking
/// player, so it happens once per attacking player however many creatures they attack with.
fn that_player_may_create_a_tapped_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if effects::ask_may(g, player, item.object, Purpose::Ask(&ASK))? {
        tokens::create_tapped(g, player, &tokens::ZOMBIE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::PLAYER_ATTACKS_ENCHANTED_PLAYER,
        that_player_may_create_a_tapped_zombie,
        "Whenever a player attacks enchanted player with one or more creatures, that attacking player may create a tapped 2/2 black Zombie creature token.",
    )
    .once_per_batch()
    .batch_by_data()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_SHALLOW_GRAVES
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

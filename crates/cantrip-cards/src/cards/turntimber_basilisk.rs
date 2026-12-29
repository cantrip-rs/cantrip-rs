use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("BlockThisCreature", "have the target creature block this creature this turn if able?", "", "Block", "Don't");

/// "You may have target creature block this creature this turn if able" (CR 603.5, 509.1c, 611.2a): asked as the ability resolves,
/// and if so the target must block the ability's source until the turn ends. Nothing is asked if the target is no longer legal (CR
/// 608.2b). Turntimber Basilisk's landfall prints it.
fn may_have_target_creature_block_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::block_this_creature_this_turn_if_able(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        may_have_target_creature_block_this,
        "Landfall \u{2014} Whenever a land you control enters, you may have target creature block this creature this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::TURNTIMBER_BASILISK
};

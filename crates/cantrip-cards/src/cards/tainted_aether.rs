use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Its controller sacrifices a creature or land of their choice." (CR 608.2h, 701.21a): whoever controls the creature as the
/// ability resolves, or controlled it last if it has left (the rulings), chooses among all their creatures and lands, that
/// creature included.
fn its_controller_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let player = g.controller(creature);
    sacrifice_chosen(g, player, item.object, 1, |c| c.is(CardType::Creature) || c.is(CardType::Land))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_ENTERS_ABOUT_IT,
        its_controller_sacrifices,
        "Whenever a creature enters, its controller sacrifices a creature or land of their choice.",
    )],
    ..oracle::TAINTED_AETHER
};

use cantrip_api::*;
use cantrip_mechanics::{pump, targets, triggers};
use cantrip_oracle as oracle;

/// "...gets -2/-2 until end of turn if that opponent controls no other creatures" (CR 608.2c, 611.2a): judged as the ability
/// resolves, over the creatures that opponent controls other than the target. If it is not a legal target the
/// ability does nothing (CR 608.2b).
fn gets_minus_two_minus_two_if_alone(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let opponent = g.controller(creature);
    let other_creature = g.permanents_of(opponent).into_iter().any(|id| id != creature && g.chars(id).is(CardType::Creature));
    if !other_creature {
        pump(g, item.object, creature, -2, -2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gets_minus_two_minus_two_if_alone,
        "When this creature enters, target creature an opponent controls gets -2/-2 until end of turn if that opponent controls no other creatures.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SKULKING_KILLER
};

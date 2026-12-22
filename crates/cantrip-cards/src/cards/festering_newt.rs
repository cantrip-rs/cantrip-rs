use cantrip_api::*;
use cantrip_mechanics::{library, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls gets -1/-1 until end of turn. That creature gets -4/-4 instead if you control a creature
/// named Bogbrew Witch." (CR 608.2c, 611.2a, 201.2a.) The Witch is no intervening if: the ability triggers and resolves either way,
/// and whether its controller controls one is looked at as it resolves, the creature getting the one modifier or the other, never
/// both. Nothing happens if the target is no longer legal (CR 608.2b).
fn shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let witch = |id| g.chars(id).is(CardType::Creature) && library::object_names(g, id).contains(&"Bogbrew Witch");
    if g.permanents_of(item.controller).into_iter().any(witch) {
        pump(g, item.object, creature, -4, -4);
    } else {
        pump(g, item.object, creature, -1, -1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        shrink,
        "When this creature dies, target creature an opponent controls gets -1/-1 until end of turn. That creature gets -4/-4 instead if you control a creature named Bogbrew Witch.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::FESTERING_NEWT
};

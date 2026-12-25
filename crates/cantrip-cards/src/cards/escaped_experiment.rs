use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, pump, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, target creature an opponent controls gets -X/-0 until end of turn, where X is the number of
/// artifacts you control" (CR 608.2h): counted as the ability resolves; the artifacts include this creature. A target that has
/// gone gets nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = artifacts_you_control(g, item.controller) as i32;
    pump(g, item.object, creature, -x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effect,
        "Whenever this creature attacks, target creature an opponent controls gets -X/-0 until end of turn, where X is the number of artifacts you control.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::ESCAPED_EXPERIMENT
};

use cantrip_api::*;
use cantrip_mechanics::{party, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature an opponent controls gets -X/-X until end of turn, where X is the number of creatures in your party" (CR
/// 700.8a, CR 611.2): X is counted as the ability resolves (CR 608.2h). This creature is itself a Rogue, but
/// counts only while it is still on the battlefield. An illegal target leaves the ability unresolved (CR 608.2b).
fn minus_x_minus_x_by_party(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = party::size(g, item.controller) as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        minus_x_minus_x_by_party,
        "When this creature enters, target creature an opponent controls gets -X/-X until end of turn, where X is the number of creatures in your party.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::DRANAS_SILENCER
};

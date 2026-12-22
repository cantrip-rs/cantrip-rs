use cantrip_api::*;
use cantrip_mechanics::{night, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -2/-2 until end of turn. If it's night, that creature gets -13/-13 until end of turn instead." One
/// effect with one amount: "instead" replaces the -2/-2, so it is -13/-13 at night and -2/-2 otherwise, never both (CR 608.2c).
/// The night condition is read as the spell resolves, so the shared `night::it_is_night` decides it (CR 732.1).
fn ambush(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = if night::it_is_night(&*g) { -13 } else { -2 };
    pump(g, item.object, creature, amount, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], ambush),
    ..oracle::OLIVIAS_MIDNIGHT_AMBUSH
};

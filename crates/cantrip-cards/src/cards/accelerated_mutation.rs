use cantrip_api::*;
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is the greatest mana value among permanents you control." One instruction;
/// the permanents are read as the spell resolves (CR 608.2h). A permanent with no mana cost has mana value 0.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = g.permanents_of(item.controller).into_iter().map(|id| g.mana_value(id)).max().unwrap_or(0) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::ACCELERATED_MUTATION };

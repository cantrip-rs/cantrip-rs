use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +X/+X until end of turn, where X is your devotion to green." One instruction; devotion is counted as the
/// spell resolves (CR 700.5, 608.2h), by the permanents you control. Green is read through the words of the text of the spell
/// (CR 612.2).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let green = g.words(item.object).color(Color::Green);
    let x = devotion(g, item.controller, green) as i32;
    instruction(g, |g| {
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::ASPECT_OF_HYDRA };

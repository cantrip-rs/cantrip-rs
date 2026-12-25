use cantrip_api::*;
use cantrip_mechanics::{artifacts_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn for each artifact you control." The artifacts are counted once, as the spell
/// resolves (CR 608.2h, 611.2a); nothing if the target is no longer legal (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let artifacts = artifacts_you_control(g, item.controller) as i32;
    pump(g, item.object, creature, -artifacts, -artifacts);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::IRRADIATE };

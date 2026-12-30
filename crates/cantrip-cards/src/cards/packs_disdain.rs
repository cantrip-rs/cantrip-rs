use cantrip_api::*;
use cantrip_mechanics::{chosen_type, permanents_with_subtype_you_control, pump, targets};
use cantrip_oracle as oracle;

/// "Choose a creature type. Target creature gets -1/-1 until end of turn for each permanent of the chosen type you control" (CR 608.2d,
/// 205.3m, 608.2h): every permanent of the type counts, a creature or not, as the spell resolves.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let chosen = chosen_type::creature_type_now(g, item.controller, item.object)?;
    let count = permanents_with_subtype_you_control(g, item.controller, chosen) as i32;
    pump(g, item.object, creature, -count, -count);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::PACKS_DISDAIN };

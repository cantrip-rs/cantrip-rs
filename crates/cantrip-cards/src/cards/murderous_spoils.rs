use cantrip_api::*;
use cantrip_mechanics::{attach::equipment_attached_to, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. It can't be regenerated. You gain control of all Equipment that were attached to it.
/// (This effect lasts indefinitely.)" (CR 701.8a, 701.19c, 611.2a, 613.1b): "were attached" is what was attached to it as the
/// spell begins to resolve, read before the creature is destroyed. That Equipment changes hands together, whether or not the
/// creature was destroyed (an indestructible one keeps it attached). If the target is no longer legal, the spell does nothing
/// (CR 608.2b).
fn destroy_and_take_its_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let equipment = equipment_attached_to(g, creature);
    g.destroy_no_regen(creature);
    g.end_sentence();
    g.gain_control_of_all(item.object, &equipment, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], destroy_and_take_its_equipment),
    ..oracle::MURDEROUS_SPOILS
};

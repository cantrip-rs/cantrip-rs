use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, unattach enchanted Equipment." (CR 701.3d, 603.6a): the Equipment this Aura is attached to comes off the
/// creature it was attached to; this Aura stays attached to the Equipment. If the Aura has left by
/// then, it is the Equipment it was last attached to (CR 608.2h).
fn unattach_enchanted_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(equipment) = g.last_attached_to(item.object) {
        g.unattach(equipment);
    }
    Ok(())
}

/// "Enchant Equipment" (CR 303.4a) and "You control enchanted Equipment." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::EQUIPMENT),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        unattach_enchanted_equipment,
        "When this Aura enters, unattach enchanted Equipment.",
    )],
    statics: &[control_changing(attached_object, "You control enchanted Equipment.")],
    ..oracle::CARRY_AWAY
};

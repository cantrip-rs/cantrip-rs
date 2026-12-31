use cantrip_api::*;
use cantrip_mechanics::attach::{attach_together, plus_pt_per_auras_and_equipment_attached_to};
use cantrip_mechanics::{choose, select, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may attach any number of Auras and Equipment you control to it" (CR 603.2, 701.3a): the choice is
/// made as the ability resolves, from the Auras and Equipment its controller controls then that can legally be attached to it (the
/// ruling; CR 701.3b), and "any number" includes none. Nothing is attached once this creature is no longer on the battlefield (CR
/// 400.7): the Auras and Equipment stay where they are.
fn attach_auras_and_equipment_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    let mut choices = g.permanents_of(item.controller);
    choices.retain(|&id| (g.chars(id).has_subtype(Subtype::Aura) || g.chars(id).has_subtype(Subtype::Equipment)) && g.can_attach(id, item.object));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Attach, choices, select::cards(select::ANY_NUMBER))?;
    attach_together(g, &chosen, item.object)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        attach_auras_and_equipment_to_this,
        "When this creature enters, you may attach any number of Auras and Equipment you control to it.",
    )],
    // "Other creatures you control get +1/+1 for each Aura and Equipment attached to this creature" (CR 613.4c, layer 7c): counted on
    // what is attached to this creature, and the others are the creatures it pumps, so this creature is not among them.
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_you_control,
        plus_pt_per_auras_and_equipment_attached_to::<1, 1>,
        "Other creatures you control get +1/+1 for each Aura and Equipment attached to this creature.",
    )],
    ..oracle::HEAVENLY_BLADEMASTER
};

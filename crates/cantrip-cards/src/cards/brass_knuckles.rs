use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equipment_count_attached_to};
use cantrip_mechanics::statics::have_double_strike;
use cantrip_mechanics::triggers::CAST_THIS_SPELL;
use cantrip_oracle as oracle;

/// Copy this spell (CR 707.10): the copy of a permanent spell becomes a token as it resolves (CR 707.10f).
fn copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell(item.object, item.controller, false)?;
    Ok(())
}

/// "Equipped creature" that has two or more Equipment attached to it (CR 301.5a, 613.1f): the creature is the one this
/// Equipment is attached to, and the count includes this Equipment, read as the layers are applied.
fn attached_with_two_or_more_equipment(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && equipment_count_attached_to(view, affected) >= 2
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(CAST_THIS_SPELL, copy_it, "When you cast this spell, copy it. (The copy becomes a token.)"),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(
        Layer::Ability,
        attached_with_two_or_more_equipment,
        have_double_strike,
        "Equipped creature has double strike as long as two or more Equipment are attached to it.",
    )],
    ..oracle::BRASS_KNUCKLES
};

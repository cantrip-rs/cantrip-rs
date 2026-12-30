use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target Equipment. If that Equipment was attached to a creature, Unforge deals 2 damage to that creature." (CR 608.2h,
/// 701.8a): the creature it was attached to is read before it is destroyed. Nothing happens when the target is gone (CR 608.2b).
fn destroy_equipment_and_damage_the_creature_it_was_on(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(equipment) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.attached_to(equipment).filter(|&id| g.chars(id).is(CardType::Creature));
    destroy_target(g, item, 0);
    if let Some(creature) = creature {
        g.end_sentence();
        g.damage(item.object, Target::Object(creature), 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EQUIPMENT], destroy_equipment_and_damage_the_creature_it_was_on),
    ..oracle::UNFORGE
};

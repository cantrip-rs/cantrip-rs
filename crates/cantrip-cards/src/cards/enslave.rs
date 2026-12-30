use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, enchanted creature deals 1 damage to its owner." (CR 120.3, 603.2): the creature this Aura
/// enchants as the ability resolves, or last enchanted if it has left (CR 608.2h), is the source of the damage, and its owner, whoever
/// controls it, is dealt it.
fn enchanted_creature_deals_1_damage_to_its_owner(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object) else { return Ok(()) };
    let owner = g.obj(creature).owner;
    g.damage(creature, Target::Player(owner), 1);
    Ok(())
}

/// "Enchant creature" (CR 303.4a) and "You control enchanted creature." (CR 613.1b, layer 2), at the Aura's timestamp (CR 613.7e),
/// for as long as it is attached.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        enchanted_creature_deals_1_damage_to_its_owner,
        "At the beginning of your upkeep, enchanted creature deals 1 damage to its owner.",
    )],
    statics: &[control_changing(attached_object, "You control enchanted creature.")],
    ..oracle::ENSLAVE
};

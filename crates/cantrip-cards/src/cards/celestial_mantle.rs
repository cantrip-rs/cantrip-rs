use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, double, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Double its controller's life total." (CR 701.10d, 608.2h): the creature the Aura enchanted as it triggered, and whoever
/// controls it as the ability resolves, or controlled it as it left (the ruling).
fn double_its_controllers_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    double::life_total(g, controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        double_its_controllers_life,
        "Whenever enchanted creature deals combat damage to a player, double its controller's life total.",
    )],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3.")],
    ..oracle::CELESTIAL_MANTLE
};

use cantrip_api::*;
use cantrip_mechanics::{attach, devoid, targets, triggers};
use cantrip_oracle as oracle;

/// "Its controller loses that much life" (CR 119.3, 608.2h): the controller of the creature that dealt the damage, or of the creature
/// as it last existed on the battlefield.
fn its_controller_loses_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        let player = g.controller(creature);
        g.lose_life(player, item.matched_damage_amount() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    block_rules: &[attach::enchanted_creature_cant_block],
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_DAMAGE,
        its_controller_loses_that_much_life,
        "Whenever enchanted creature deals damage, its controller loses that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    enchant: Some(targets::CREATURE),
    ..oracle::VISIONS_OF_BRUTALITY
};

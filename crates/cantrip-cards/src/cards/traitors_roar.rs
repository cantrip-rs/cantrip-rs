use cantrip_api::*;
use cantrip_mechanics::{conspire, fight, targets};
use cantrip_oracle as oracle;

/// "Tap target untapped creature. It deals damage equal to its power to its controller." (CR 701.26a, 120.3, 608.2h): the creature is
/// tapped as the spell resolves; then it deals as much damage as its power is, as it is then, to the player that controls it at that
/// moment. If it has become tapped it is no longer a legal target, and nothing happens (CR 608.2b).
fn tap_it_and_it_deals_its_power_to_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    let controller = g.controller(creature);
    let amount = fight::damage_equal_to_power(g, creature);
    g.damage(creature, Target::Player(controller), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UNTAPPED_CREATURE], tap_it_and_it_deals_its_power_to_its_controller),
    optional_cost: Some(conspire::OPTIONAL),
    labels: &["Cast without conspire", "Conspire: tap two untapped creatures you control that share a color with it"],
    abilities: &[conspire::printed("Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)")],
    ..oracle::TRAITORS_ROAR
};

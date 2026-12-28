use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Tap target untapped creature. That creature deals damage equal to its power to its controller." (CR 701.26a, 120.3, 608.2b,
/// 608.2h): "untapped" is a targeting restriction, so a creature tapped before this resolves is no longer a legal target and nothing
/// happens (the ruling). The creature is tapped, then deals damage equal to the power it has then to the player that controls it
/// then, as the damage's source.
fn tap_it_and_it_deals_its_power_to_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.end_sentence();
    let controller = g.controller(creature);
    let amount = fight::damage_equal_to_power(g, creature);
    g.damage(creature, Target::Player(controller), amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UNTAPPED_CREATURE], tap_it_and_it_deals_its_power_to_its_controller),
    ..oracle::BACKLASH
};

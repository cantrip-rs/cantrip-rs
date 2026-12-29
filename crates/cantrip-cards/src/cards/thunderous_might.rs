use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, pump, targets, triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// "Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is your devotion to red." (CR 508.1m, 700.5):
/// the attacking creature, the trigger's subject, gets X power until the end of the turn, X counted as the trigger resolves by
/// the permanents you control, this Aura's own {R} among them. Red is read through the words of this card's text (CR 612.2).
fn enchanted_creature_gets_plus_x_power_for_red_devotion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    let red = g.words(item.object).color(Color::Red);
    let x = devotion(g, item.controller, red) as i32;
    pump(g, item.object, attacker, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ATTACHED_CREATURE_ATTACKS_SUBJECT,
        enchanted_creature_gets_plus_x_power_for_red_devotion,
        "Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is your devotion to red.",
    )],
    ..oracle::THUNDEROUS_MIGHT
};

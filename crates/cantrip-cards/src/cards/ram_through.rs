use cantrip_api::*;
use cantrip_mechanics::{excess, fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control deals damage equal to its power to target creature you don't control. If the creature you control has
/// trample, excess damage is dealt to that creature's controller instead." (CR 120.3, 120.4a, 608.2b, 608.2h): if either target is
/// illegal nothing is dealt (the ruling). The power and the trample are read as this resolves; with trample the excess is worked out
/// and both parts are dealt at once.
fn ram(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(creature), Some(victim)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    if g.chars(creature).has(Keyword::Trample) {
        let amount = fight::damage_equal_to_power(g, creature);
        excess::damage_with_excess_to_its_controller(g, creature, victim, amount);
    } else {
        fight::bite(g, creature, victim);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL], ram),
    ..oracle::RAM_THROUGH
};

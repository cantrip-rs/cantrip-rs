use cantrip_api::*;
use cantrip_mechanics::{devotion, haste_until_end_of_turn, pump, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "At the beginning of combat on your turn, another target creature you control gains haste and gets +X/+X until end of turn,
/// where X is that creature's power" (CR 608.2h): X is its power as the ability resolves, a negative power counting as 0.
fn haste_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0);
    instruction(g, |g| {
        haste_until_end_of_turn(g, item.object, creature);
        pump(g, item.object, creature, x, x);
    });
    Ok(())
}

/// Indestructible is the content's keyword. Xenagos is not a creature while your devotion to red and green is less than seven
/// (the same devotion rule as Mogis, with the two colors of Xenagos's cost).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Red as u8) | (1 << Color::Green as u8) }, 7>(
        "As long as your devotion to red and green is less than seven, Xenagos isn't a creature.",
    )],
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        haste_and_grow,
        "At the beginning of combat on your turn, another target creature you control gains haste and gets +X/+X until end of turn, where X is that creature's power.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::XENAGOS_GOD_OF_REVELS
};

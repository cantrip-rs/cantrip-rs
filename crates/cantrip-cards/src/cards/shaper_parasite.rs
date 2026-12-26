use cantrip_api::*;
use cantrip_mechanics::{choose, morph, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature gets +2/-2 or -2/+2 until end of turn" (CR 608.2d): which is chosen as the ability resolves, and not if the target is
/// gone (CR 608.2b).
fn plus_two_minus_two_or_the_reverse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let (power, toughness) = [(2, -2), (-2, 2)][usize::from(choose::option(g, item.controller, item.object, item.ability.card, 0..2)?)];
    pump(g, item.object, creature, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    abilities: &[triggered(triggers::THIS_TURNED_FACE_UP, plus_two_minus_two_or_the_reverse, "When this creature is turned face up, target creature gets +2/-2 or -2/+2 until end of turn.")
        .targets(&[targets::CREATURE])],
    labels: &["+2/-2", "-2/+2"],
    ..oracle::SHAPER_PARASITE
};

use cantrip_api::*;
use cantrip_mechanics::{fight, flashback, targets};
use cantrip_oracle as oracle;

/// "Tap target untapped creature you control. If you do, it deals damage equal to its power to target attacking or blocking creature an
/// opponent controls" (CR 701.26a, 608.2c, 120.3): the creature that is tapped is the source of the damage. It is tapped even if the other
/// target is gone (CR 608.2b), and deals nothing if it was not tapped.
fn tap_for_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let victim = targets::object(g, item, 1);
    g.tap(creature);
    if let Some(victim) = victim
        && g.obj(creature).tapped
    {
        fight::bite(g, creature, victim);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UNTAPPED_CREATURE_YOU_CONTROL, targets::ATTACKING_OR_BLOCKING_CREATURE_AN_OPPONENT_CONTROLS], tap_for_its_power),
    ways: &[flashback::way(cost("{1}{W}").and(life(3)), "Flashback\u{2014}{1}{W}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::SPIRIT_FLARE
};

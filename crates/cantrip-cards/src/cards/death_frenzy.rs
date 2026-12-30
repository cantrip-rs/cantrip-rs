use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers::CREATURE_DIES};
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn. Whenever a creature dies this turn, you gain 1 life." The -2/-2 goes to the creatures
/// there as the spell resolves (CR 611.2c); the creatures it kills die as a state-based action after the spell has resolved (CR 704.5f),
/// so the delayed triggered ability (CR 603.7a, 603.7b) is created first and sees them. They need not be
/// creatures the -2/-2 went to: any creature that dies later this turn triggers it too.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -2, -2);
    g.end_sentence();
    delayed::this_turn(g, item, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    // "You" is the spell's controller as it resolved (CR 603.7d); the trigger looks back (CR 603.10a).
    delayed: &[triggered(CREATURE_DIES, effects::gain_life_amount::<1>, "Whenever a creature dies this turn, you gain 1 life.")],
    ..oracle::DEATH_FRENZY
};

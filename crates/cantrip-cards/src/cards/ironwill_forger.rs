use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{commander, myriad, targets};
use cantrip_oracle as oracle;

/// "Target nonlegendary creature you control gains myriad until end of turn" (CR 702.116a, 611.2a). The granted ability is
/// the delayed ability 1 of this ability's card (a Clone's copied card, CR 707.2), myriad's attack trigger; its exile at end of
/// combat is delayed ability 0.
fn grant_myriad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 1)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        grant_myriad,
        "Lieutenant \u{2014} At the beginning of combat on your turn, if you control your commander, target nonlegendary creature you control gains myriad until end of turn.",
    )
    .targets(&[targets::NONLEGENDARY_CREATURE_YOU_CONTROL])
    // The lieutenant's intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
    .condition(commander::you_control_your_commander)],
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    ..oracle::IRONWILL_FORGER
};

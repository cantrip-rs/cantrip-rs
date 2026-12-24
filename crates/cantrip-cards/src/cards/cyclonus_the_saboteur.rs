use cantrip_api::*;
use cantrip_mechanics::{convert, effects, living_metal::LIVING_METAL, more_than_meets_the_eye, triggers};
use cantrip_oracle as oracle;

/// "It connives. Then if Cyclonus's power is 5 or greater, convert it" (CR 701.50a, 608.2c).
fn connive_then_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_connives(g, item)?;
    if g.chars(item.object).power.unwrap_or(0) >= 5 { convert::convert_self(g, item) } else { Ok(()) }
}

/// "Convert it. If you do, there is an additional beginning phase after this phase" (CR 500.8, 501.1): the untap, upkeep and draw
/// steps come after the rest of this combat phase, and only if it was converted.
fn convert_for_a_beginning_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.convert(item.object)? {
        g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Beginning)]);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        convert_for_a_beginning_phase,
        "Whenever Cyclonus deals combat damage to a player, convert it. If you do, there is an additional beginning phase after this phase. (The beginning phase includes the untap, upkeep, and draw steps.)",
    )],
    ..oracle::CYCLONUS_CYBERTRONIAN_FIGHTER
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{5}{U}{B}"), "More Than Meets the Eye {5}{U}{B} (You may cast this card converted for {5}{U}{B}.)")],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        connive_then_convert,
        "Whenever Cyclonus deals combat damage to a player, it connives. Then if Cyclonus's power is 5 or greater, convert it. (To have a creature connive, draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)",
    )],
    back: Some(&BACK),
    ..oracle::CYCLONUS_THE_SABOTEUR
};

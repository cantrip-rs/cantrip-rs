use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target creature gets +2/+2 and loses all abilities until end of turn." (CR 611.2a, 613.1f, 613.4c): one instruction,
/// for the target alone. Nothing is done if it is no longer legal as the trigger resolves (CR 608.2b).
fn pump_and_lose_all_abilities(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, target, EffectKind::Pump(2, 2), Duration::EndOfTurn);
        g.add_effect(item.object, target, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
    });
    Ok(())
}

/// Primordial Plasm: "At the beginning of combat on your turn, another target creature gets +2/+2 and loses all abilities until
/// end of turn." (CR 507.1, 603.2)
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        pump_and_lose_all_abilities,
        "At the beginning of combat on your turn, another target creature gets +2/+2 and loses all abilities until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::PRIMORDIAL_PLASM
};

/// "When this Siege enters, put a +1/+1 counter on target creature you control. Then that creature fights up to one target
/// creature you don't control." (CR 122.1, 701.14b): the second target is optional.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        fight::plus_one_counters_on_first_target_then_it_fights_second::<1>,
        "When this Siege enters, put a +1/+1 counter on target creature you control. Then that creature fights up to one target creature you don't control.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_MURAGANDA
};

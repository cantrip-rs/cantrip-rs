use cantrip_api::*;
use cantrip_mechanics::{effects, firebending, pump, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to one target creature gets +2/+0 and gains firebending 2 until end of turn." (CR 611.2a, 613.6, 702.189a): one
/// sentence, so both at once; with no target chosen or a target no longer legal, nothing.
fn target_gets_and_gains_firebending(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let this = item.ability.card;
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 0);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            target_gets_and_gains_firebending,
            "At the beginning of combat on your turn, up to one target creature gets +2/+0 and gains firebending 2 until end of turn.",
        )
        .targets(&[targets::CREATURE.between(0, 1)]),
        ability(cost("{R}"), effects::charge_counters_on_self::<1>, "{R}: Put a charge counter on this artifact."),
        ability(
            remove_counters(CounterKind::Charge, 50),
            effects::damage_first_target::<50>,
            "Remove fifty charge counters from this artifact: It deals 50 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    // The granted ability (the card's delayed ability 0).
    delayed: &[firebending::trigger::<2>("Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)")],
    ..oracle::FIRE_NATION_TURRET
};

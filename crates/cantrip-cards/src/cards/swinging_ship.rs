use cantrip_api::*;
use cantrip_mechanics::{attractions, effects};
use cantrip_oracle as oracle;

/// "After the first combat phase this turn, there's an additional combat phase. At the beginning of that combat, ..."
/// (CR 500.8, 603.7a-b): anchored to this turn's first combat phase, current or still to come, and nothing is added once it is
/// over. No main phase follows the added one, and the delayed ability is bound to that combat alone.
fn add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let phases = g.add_phases(PhaseAnchor::Combat(1), &[PhaseSpec::Whole(Phase::Combat)]);
    if let Some(&phase) = phases.first() {
        g.delayed_trigger(
            DelayedWhen::PhaseStep { step: Step::BeginCombat, phase },
            item.object,
            item.controller,
            AbilityRef::delayed(item.ability.card, 0),
            Target::None,
        );
    }
    Ok(())
}

/// "Untap all creatures that attacked this turn" (CR 701.26b, 508.1), whoever controls them.
fn untap(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    effects::untap_creatures_that_attacked_this_turn(g);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        add_a_combat_phase,
        "Visit — After the first combat phase this turn, there's an additional combat phase. At the beginning of that combat, untap all creatures that attacked this turn.",
    )],
    delayed: &[delayed_trigger(untap, "At the beginning of that combat, untap all creatures that attacked this turn.")],
    ..oracle::SWINGING_SHIP
};

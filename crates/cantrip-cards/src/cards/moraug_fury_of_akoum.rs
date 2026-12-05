use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Each creature you control gets +1/+0 for each time it has attacked this turn" (CR 613.4c, layer 7c; CR 611.3a): each
/// creature its own count - the declarations of attackers this turn that declared that object (CR 508.1), whoever declared
/// them and whether or not Moraug was on the battlefield then (the 2020-09-25 ruling). One put onto the battlefield attacking
/// was never declared (CR 508.4), and one that left and came back is a new object with no attacks (CR 400.7). The layers ask
/// again whenever characteristics are computed, so the bonus grows with each declaration and is gone when the turn ends.
fn plus_one_power_per_attack_this_turn(q: &dyn LayerQuery, _: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let attacks = q.history().this_turn().iter().filter(|r| matches!(r.event, Event::Attacks { attacker, .. } if attacker == creature)).count() as i32;
    chars.power = chars.power.map(|v| v + attacks);
}

/// The intervening "if it's your main phase" (CR 603.4): a main phase, precombat or postcombat (CR 505.1), of a turn of the
/// ability's controller, checked as the land enters and again as the ability resolves.
fn your_main_phase(q: &dyn Query, asker: &Asker) -> bool {
    q.state().turn.active == asker.controller && q.state().turn.step().is_main()
}

/// "There's an additional combat phase after this phase. At the beginning of that combat, untap all creatures you control"
/// (CR 500.8, 603.7a-b): the combat is inserted directly after the main phase under way, ahead of any added there before
/// (no main phase follows it: the 2020-09-25 ruling), and the delayed ability is bound to that combat alone.
fn additional_combat_that_untaps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let phases = g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat)]);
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

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::your_creatures,
        plus_one_power_per_attack_this_turn,
        "Each creature you control gets +1/+0 for each time it has attacked this turn.",
    )],
    abilities: &[triggered(
        triggers::LANDFALL,
        additional_combat_that_untaps,
        "Landfall \u{2014} Whenever a land you control enters, if it's your main phase, there's an additional combat phase after this phase. At the beginning of that combat, untap all creatures you control.",
    )
    .condition(your_main_phase)],
    delayed: &[delayed_trigger(
        effects::untap_all_creatures_you_control,
        "At the beginning of that combat, untap all creatures you control.",
    )],
    ..oracle::MORAUG_FURY_OF_AKOUM
};

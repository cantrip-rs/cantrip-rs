use cantrip_api::*;
use cantrip_mechanics::freerunning;
use cantrip_oracle as oracle;

/// "Untap all creatures you control that attacked this turn" (CR 701.26b, 508.1): the creatures the caster controls as it
/// resolves that were declared as attackers this turn, untapped together. Creatures on the other side are not touched,
/// unlike `effects::untap_creatures_that_attacked_this_turn`, which Own the Day and World at War print. A creature that
/// was tapped for another reason and did not attack stays tapped.
fn untap_your_attackers(g: &mut dyn Game, item: &StackItem) {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.history().attacked_this_turn(id)).collect();
    g.untap_together(&creatures);
}

/// "If it's your main phase, there is an additional combat phase after this phase, followed by an additional main phase"
/// (CR 500.8): inserted after this main phase. Cast in another player's main phase, as Leyline of Anticipation allows, it adds none:
/// Own the Day and World at War, which say "after this main phase" alone, do not ask whose it is.
fn untap_and_add_phases(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_your_attackers(g, item);
    g.end_sentence();
    if g.state().turn.active == item.controller && g.state().turn.step().is_main() {
        g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat), PhaseSpec::Whole(Phase::Main)]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], untap_and_add_phases),
    ways: &[freerunning::way(mana("{2}{R}"), "Freerunning {2}{R}")],
    ..oracle::OVERPOWERING_ATTACK
};

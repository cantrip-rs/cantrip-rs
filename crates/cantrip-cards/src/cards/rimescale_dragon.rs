use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{2}{S}: Tap target creature and put an ice counter on it." (CR 701.26a, 122.1, 608.2b): an illegal target does nothing; a
/// legal one is tapped whether or not it was untapped, and gets its ice counter either way (CR 122.1, the counter goes on as the
/// ability resolves). Stun counters are the same shape in `effects::tap_and_stun`, but this one is an ice counter.
fn tap_and_ice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    g.add_counters(creature, CounterKind::Ice, 1);
    Ok(())
}

/// "Creatures with ice counters on them don't untap during their controllers' untap steps" (CR 502.3): every creature with an ice
/// counter on it, whichever player controls it, judged as it is now, so the counter put on by the ability above counts whether
/// or not the creature was tapped (the 2006 ruling: the last ability affects all permanents with ice counters on them). A rule of
/// the Dragon, not an ability of the creature (CR 113.1a): the creature's own abilities do not decide whether it untaps.
fn creatures_with_ice_dont_untap(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.obj(id).counters(CounterKind::Ice) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{S}"), tap_and_ice, "{2}{S}: Tap target creature and put an ice counter on it. ({S} can be paid with one mana from a snow source.)")
        .targets(&[targets::CREATURE])],
    untap_bans: &[creatures_with_ice_dont_untap],
    ..oracle::RIMESCALE_DRAGON
};

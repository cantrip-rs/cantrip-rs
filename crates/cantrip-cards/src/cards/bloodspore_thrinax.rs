use cantrip_api::*;
use cantrip_mechanics::devour;
use cantrip_oracle as oracle;

/// The +1/+1 counters on Bloodspore Thrinax itself, which every other creature you control gets as it enters.
fn thrinax_counters(q: &dyn Query, asker: &Asker) -> i32 {
    q.state().obj(asker.source).counters(CounterKind::PlusOne)
}

/// "Each other creature you control enters with an additional X +1/+1 counters on it" (CR 614.1c, 122.6): a creature you control
/// entering the battlefield, other than this one. X is counted as that creature enters. Thrinax is not on the battlefield as it enters
/// (CR 614.12), so it is not affected by its own ability.
fn other_creature_you_control_enters(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.controller == asker.controller
            && z.object != asker.source
            && q.chars(z.object).is(CardType::Creature))
}

fn add_thrinax_counters(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    let more = thrinax_counters(q, asker);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += more;
    }
}

/// "Devour 1" (CR 702.82a) and the counter-granting ability above.
pub static CARD: CardDef = CardDef {
    enters: Some(devour::creatures::<1>),
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        other_creature_you_control_enters,
        add_thrinax_counters,
        "Each other creature you control enters with an additional X +1/+1 counters on it, where X is the number of +1/+1 counters on this creature.",
    )],
    ..oracle::BLOODSPORE_THRINAX
};

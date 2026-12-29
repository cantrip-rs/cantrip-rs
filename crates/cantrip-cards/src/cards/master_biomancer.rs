use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each other creature you control enters ..." (CR 614.1c, 614.12): another permanent about to enter under Master Biomancer's
/// controller that would be a creature there. Master Biomancer is not on the battlefield as it enters, nor for a creature
/// entering at the same moment.
fn another_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature))
}

/// The counters by its power as the creature is entering (the ruling), none for a power below zero (CR 107.1b), and the type
/// whatever that power is, in this card's words (CR 612.2).
fn counters_and_a_mutant(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    let more = q.chars(asker.source).power.unwrap_or(0).max(0);
    let mutant = q.words(asker.source).subtype(Subtype::Mutant);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += more;
        z.subtypes = z.subtypes.with(mutant);
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_creature_enters_under_you,
        counters_and_a_mutant,
        "enters with additional +1/+1 counters equal to Master Biomancer's power and as a Mutant in addition to its other types",
    )],
    ..oracle::MASTER_BIOMANCER
};

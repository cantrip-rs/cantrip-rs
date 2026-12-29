use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Each other creature you control enters with a number of additional +1/+1 counters on it equal to Arwen's toughness" (CR
/// 614.1c, 614.12, 122.6): another permanent about to enter under Arwen's controller that would be a creature there. Arwen is not
/// on the battlefield as she enters, nor are creatures entering with her (the ruling).
fn another_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature))
}

/// Arwen's toughness as the creature is entering (the ruling); a toughness below zero adds none (CR 107.1b).
fn add_arwens_toughness(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    let more = q.chars(asker.source).toughness.unwrap_or(0).max(0);
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += more;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_creature_enters_under_you,
        add_arwens_toughness,
        "enters with additional +1/+1 counters equal to Arwen's toughness",
    )],
    ..oracle::ARWEN_WEAVER_OF_HOPE
};

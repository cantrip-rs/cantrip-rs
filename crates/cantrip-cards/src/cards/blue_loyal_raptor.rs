use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with};
use cantrip_oracle as oracle;

/// "Each other Dinosaur you control enters with ..." (CR 614.1c, 122.6): another permanent about to enter under this permanent's
/// controller that is a Dinosaur as it would exist on the battlefield (CR 614.12), card or token alike, while Blue has a counter to
/// give. Blue is not on the battlefield as she enters, so a Dinosaur entering at the same time gets nothing. The type is read
/// through Blue's words (CR 612.2).
fn another_dinosaur_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && effects::counters_on(q, asker.source) > 0
            && q.chars(z.object).has_subtype(q.words(asker.source).subtype(Subtype::Dinosaur)))
}

/// "For each kind of counter on Blue, Loyal Raptor, ... a counter of that kind on it" (CR 122.1): one of each kind, however many of it
/// Blue has.
fn a_counter_of_each_kind_on_this(q: &dyn Query, asker: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        for kind in CounterKind::ALL {
            if q.obj(asker.source).counters(kind) > 0 {
                z.counters[kind as usize] += 1;
            }
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[partner_with!("Owen Grady, Raptor Trainer", "Partner with Owen Grady, Raptor Trainer (When this creature enters, target player may put Owen into their hand from their library, then shuffle.)")],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_dinosaur_enters_under_you,
        a_counter_of_each_kind_on_this,
        "puts a counter of each kind on Blue on it",
    )],
    ..oracle::BLUE_LOYAL_RAPTOR
};

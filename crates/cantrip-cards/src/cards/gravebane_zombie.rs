use cantrip_api::*;
use cantrip_mechanics::replacements::this_would_die;
use cantrip_oracle as oracle;

/// "... put it on top of its owner's library instead" (CR 614.1a): the move from the battlefield to a graveyard goes to its
/// owner's library, where a card that arrives in a library without an order goes on top (the library's arrival, as Library
/// of Leng's discard replacement does). The card is the one that would have died, so it leaves the battlefield in the same event.
fn on_top_of_its_owners_library_instead(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::library(q.obj(z.object).owner);
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        this_would_die,
        on_top_of_its_owners_library_instead,
        "puts it on top of its owner's library instead of letting it die",
    )],
    ..oracle::GRAVEBANE_ZOMBIE
};

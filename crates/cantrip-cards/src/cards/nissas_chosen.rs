use cantrip_api::*;
use cantrip_mechanics::replacements::this_would_die;
use cantrip_oracle as oracle;

/// "... put it on the bottom of its owner's library instead" (CR 614.1a, 400.3): the move from the battlefield to a graveyard goes to
/// the bottom of its owner's library, whoever controls it, so it never dies (CR 700.4).
fn on_the_bottom_of_its_owners_library_instead(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.to = Zone::library(q.obj(z.object).owner);
        z.bottom = true;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        this_would_die,
        on_the_bottom_of_its_owners_library_instead,
        "puts it on the bottom of its owner's library instead of letting it die",
    )],
    ..oracle::NISSAS_CHOSEN
};

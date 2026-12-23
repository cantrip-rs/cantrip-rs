use cantrip_api::*;
use cantrip_oracle as oracle;

/// Another permanent entering the battlefield, under any player's control, while Archelos is tapped or untapped as `tapped` says.
/// It is asked as the permanent enters, so what enters together with Archelos is not changed (the 2020-11-10 ruling), and
/// whatever the event says of the permanent so far: with one Archelos tapped and another untapped, both apply to a permanent
/// put onto the battlefield tapped, and its controller orders them (CR 616.1).
fn another_enters_while(q: &dyn Query, asker: &Asker, proposal: &Proposal, tapped: bool) -> bool {
    let Proposal::ZoneChange(z) = proposal else { return false };
    z.to.is(ZoneKind::Battlefield) && z.object != asker.source && q.obj(asker.source).tapped == tapped
}

/// "As long as Archelos is tapped, other permanents ..." (CR 614.1d).
fn another_enters_while_tapped(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    another_enters_while(q, asker, proposal, true)
}

/// "As long as Archelos is untapped, other permanents ..." (CR 614.1d).
fn another_enters_while_untapped(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    another_enters_while(q, asker, proposal, false)
}

fn enters_tapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = true;
    }
}

fn enters_untapped(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.tapped = false;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(ReplacementKind::ZoneChange, another_enters_while_tapped, enters_tapped, "other permanents enter tapped"),
        replacement(ReplacementKind::ZoneChange, another_enters_while_untapped, enters_untapped, "other permanents enter untapped"),
    ],
    ..oracle::ARCHELOS_LAGOON_MYSTIC
};

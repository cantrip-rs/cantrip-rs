use cantrip_api::*;
use cantrip_mechanics::replacements::{double_counters_applies, double_counters_apply};
use cantrip_oracle as oracle;

/// "If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of counters on
/// that permanent or player instead" (CR 122.6, 614.1a): keyed to who puts them (CR 122.6a), never to the recipient.
fn you_put(_q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    double_counters_applies(proposal, asker)
}

fn double(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    double_counters_apply(proposal);
}

/// "If an opponent would put one or more counters on a permanent or player" (CR 122.6, 614.1a): the player who puts them
/// (CR 122.6a) is an opponent of this permanent's controller, on a permanent or a player alike. The core offers a replacement
/// only a placement of one or more counters (`replace::counters`, `counters::prepare_player`).
fn opponent_puts(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let putter = match proposal { Proposal::Counters(c) => c.putter, Proposal::PlayerCounters(c) => c.putter, _ => return false };
    q.state().opponents(asker.controller).any(|opponent| opponent == putter)
}

/// "... they put half that many of each of those kinds of counters on that permanent or player instead, rounded down": a
/// kind of one becomes none, and a placement left with none puts nothing and announces nothing.
fn half(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        for n in c.counts.iter_mut() {
            *n /= 2;
        }
    } else if let Proposal::PlayerCounters(c) = proposal {
        c.poison /= 2;
        c.energy /= 2;
        c.experience /= 2;
        c.rad /= 2;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(ReplacementKind::Counters, you_put, double, "puts twice that many counters"),
        replacement(ReplacementKind::Counters, opponent_puts, half, "puts half that many counters, rounded down"),
    ],
    ..oracle::VORINCLEX_MONSTROUS_RAIDER
};

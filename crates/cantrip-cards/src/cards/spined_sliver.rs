use cantrip_api::*;
use cantrip_mechanics::rampage;
use cantrip_oracle as oracle;

/// "Whenever a Sliver becomes blocked" (CR 509.3c, 603.2): once for each such attacker, whoever controls it and however many
/// creatures block it. The attacker is the subject. The type is read through the words of the source's text (CR 612.2).
fn a_sliver_becomes_blocked(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::BecameBlocked { attacker } if q.chars(attacker).has_subtype(q.words(source).subtype(Subtype::Sliver)) => {
            Fired::about(Target::Object(attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, a_sliver_becomes_blocked),
        rampage::becomes_blocked_gets_for_each_blocker::<1, 1>,
        "Whenever a Sliver becomes blocked, that Sliver gets +1/+1 until end of turn for each creature blocking it.",
    )],
    ..oracle::SPINED_SLIVER
};

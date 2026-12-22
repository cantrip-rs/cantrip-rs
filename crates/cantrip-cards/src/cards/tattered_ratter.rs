use cantrip_api::*;
use cantrip_mechanics::triggers::subject_gets;
use cantrip_oracle as oracle;

/// "Whenever a Rat you control becomes blocked" (CR 509.1h, 603.2): the creature that became blocked, one of yours that is a Rat
/// (read through the words of this creature's text, CR 612), is the subject; once per Rat that becomes blocked, however many
/// creatures block it. Tattered Ratter is not itself a Rat.
fn rat_you_control_becomes_blocked(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::BecameBlocked { attacker } = event else { return None };
    if q.controller(*attacker) == asker.controller && q.chars(*attacker).has_subtype(q.words(asker.source).subtype(Subtype::Rat)) {
        return Fired::about(Target::Object(*attacker));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, rat_you_control_becomes_blocked),
        subject_gets::<2, 0>,
        "Whenever a Rat you control becomes blocked, it gets +2/+0 until end of turn.",
    )],
    ..oracle::TATTERED_RATTER
};

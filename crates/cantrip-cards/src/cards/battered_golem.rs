use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever an artifact enters" (CR 603.6a): an artifact under any player's control, this creature included if it is one.
/// No shared trigger constant matches an artifact under any player's control, so the matcher is private to this card.
fn artifact_enters(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, artifact_enters),
        effects::may_untap_this_if_tapped,
        "Whenever an artifact enters, you may untap this creature.",
    )],
    ..oracle::BATTERED_GOLEM
};

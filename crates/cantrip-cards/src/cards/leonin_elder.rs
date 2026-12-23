use cantrip_api::*;
use cantrip_mechanics::effects::may_gain_1_life;
use cantrip_oracle as oracle;

/// "Whenever an artifact enters" (CR 603.6a): an artifact entering the battlefield under anyone's control, the source included if it is one.
fn an_artifact_enters(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => Fired::PLAIN,
        _ => None,
    }
}

/// "You may gain 1 life" (CR 603.2, 119.3): the controller is asked as the ability resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, an_artifact_enters),
        may_gain_1_life,
        "Whenever an artifact enters, you may gain 1 life.",
    )],
    ..oracle::LEONIN_ELDER
};

use cantrip_api::*;
use cantrip_mechanics::{effects, modular};
use cantrip_oracle as oracle;

/// "Whenever another artifact enters" (CR 603.6a): an artifact other than this creature, under any player's control.
fn another_artifact_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if *new != source && to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

const ANOTHER_ARTIFACT_ENTERS: Trigger = when(EventMask::ZONE_CHANGE, another_artifact_enters);

pub static CARD: CardDef = CardDef {
    enters: Some(modular::enters::<1>),
    abilities: &[
        triggered(
            ANOTHER_ARTIFACT_ENTERS,
            effects::plus_one_counter_on_this,
            "Whenever another artifact enters, put a +1/+1 counter on this creature.",
        ),
        modular::TRIGGER,
    ],
    ..oracle::ARCBOUND_CRUSHER
};

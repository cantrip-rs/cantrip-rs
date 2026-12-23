use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever an artifact enters" (CR 603.6a): any artifact, under any controller, as it entered. Grinding Station is an
/// artifact too, so it sees its own entry as the card's text does.
fn artifact_enters(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.chars(*new).is(CardType::Artifact) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(sacrifice(1, targets::filters::artifact)), effects::target_player_mills::<3>, "{T}, Sacrifice an artifact: Target player mills three cards.")
            .targets(&[targets::PLAYER]),
        triggered(when(EventMask::ZONE_CHANGE, artifact_enters), effects::may_untap_self, "Whenever an artifact enters, you may untap this artifact."),
    ],
    ..oracle::GRINDING_STATION
};

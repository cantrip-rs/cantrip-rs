use cantrip_api::*;
use cantrip_mechanics::{library, triggers, zone_cast_from};
use cantrip_oracle as oracle;

/// "Spells you cast from exile have convoke" (CR 702.51a, 601.2f-h) as a `CardDef::grants_pay_with` entry: whoever's exile zone the
/// spell was cast from, and only while this creature is on the battlefield.
fn spells_from_exile_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && zone_cast_from(q, spell) == Some(ZoneKind::Exile) {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

pub static CARD: CardDef = CardDef {
    grants_pay_with: &[spells_from_exile_have_convoke],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| library::search_exile_face_down_may_play(g, item.controller, item.controller, item.object),
        "When this creature enters, search your library for a card, exile it face down, then shuffle. For as long as that card remains exiled, you may play it.",
    )],
    ..oracle::HOARDING_BROODLORD
};

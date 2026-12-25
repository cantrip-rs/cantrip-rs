use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When an opponent plays a nonbasic land" (CR 205.4c, 305.1): `triggers::an_opponent_plays_a_land`, of a land without the supertype
/// basic.
fn an_opponent_plays_a_nonbasic_land(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::LandPlayed { land, .. } if !q.chars(*land).supertypes.basic => triggers::an_opponent_plays_a_land(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::LAND_PLAYED, an_opponent_plays_a_nonbasic_land),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 3, &[Subtype::Beast])),
        "When an opponent plays a nonbasic land, if this permanent is an enchantment, it becomes a 3/3 Beast creature.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::HIDDEN_HERD
};

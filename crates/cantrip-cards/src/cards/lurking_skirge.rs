use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm, this_is_an_enchantment};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When a creature is put into an opponent's graveyard from the battlefield" (CR 700.4, 603.10a): `triggers::creature_dies`, into the
/// graveyard of an opponent of the ability's controller. It is its owner's graveyard (CR 400.3), whoever controlled it.
fn a_creature_is_put_into_an_opponents_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { to, .. } if q.state().opponents(me.controller).any(|o| *to == Zone::graveyard(o)) => {
            triggers::creature_dies(q, me.source, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_is_put_into_an_opponents_graveyard),
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(3, 2, &[Subtype::Phyrexian, Subtype::Imp]).with(&[Keyword::Flying])),
        "When a creature is put into an opponent's graveyard from the battlefield, if this permanent is an enchantment, it becomes a 3/2 Phyrexian Imp creature with flying.",
    )
    .condition(this_is_an_enchantment)],
    ..oracle::LURKING_SKIRGE
};

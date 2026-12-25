use cantrip_api::*;
use cantrip_mechanics::{manifest, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to one or more blocking creatures" (CR 509.1g, 510.2, 603.2c): to a creature that
/// is blocking as the damage is dealt, so not to the attacker it blocks itself; once for all of them it damages at one time.
fn deals_combat_damage_to_a_blocking_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { target: Target::Object(id), .. } if q.is_blocking(*id) => {
            triggers::deals_combat_damage_to_a_creature(q, source, event).and(Fired::PLAIN)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, deals_combat_damage_to_a_blocking_creature),
        manifest::controller_manifests,
        "Whenever this creature deals combat damage to one or more blocking creatures, manifest the top card of your library.",
    )
    .once_per_batch()],
    ..oracle::ARASHIN_WAR_BEAST
};

use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets, triggers};
use cantrip_oracle as oracle;

/// "When enchanted creature becomes tapped" (CR 603.2, 701.26a): the creature this Aura enchants is tapped by any path, the
/// subject: "destroy it" destroys that creature even if Cryoshatter has left the battlefield or enchants another creature by
/// then. The "is dealt damage" half is the shared condition (`ENCHANTED_CREATURE_DEALT_DAMAGE`, CR 120.2, 603.2c), with the
/// same subject; a tapping is its own trigger event, never added to the damage.
fn enchanted_creature_becomes_tapped(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Tapped { permanent, .. } if q.attached_to(source) == Some(*permanent) => Fired::about(Target::Object(*permanent)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALT_DAMAGE.or_when(EventMask::TAPPED, enchanted_creature_becomes_tapped),
        effects::destroy_subject,
        "When enchanted creature becomes tapped or is dealt damage, destroy it.",
    )],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<-5, 0>, "Enchanted creature gets -5/-0.")],
    ..oracle::CRYOSHATTER
};

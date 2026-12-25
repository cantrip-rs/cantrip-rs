use cantrip_api::*;
use cantrip_mechanics::{manifest, modified, triggers};
use cantrip_oracle as oracle;

/// "Whenever a modified creature you control dies" (CR 700.4, 700.9, 603.10a): the creature as it last was on the battlefield, with
/// a counter on it, equipped, or enchanted by an Aura its controller controlled - this creature too.
fn modified_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if modified::is_modified(q, *old) => triggers::creature_you_control_dies(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, modified_creature_you_control_dies),
        manifest::controller_manifests,
        "Whenever a modified creature you control dies, manifest the top card of your library.",
    )],
    ..oracle::GUARDIAN_OF_THE_FORGOTTEN
};

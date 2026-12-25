use cantrip_api::*;
use cantrip_mechanics::{effects, manifest_dread, triggers};
use cantrip_oracle as oracle;

/// "Manifest dread twice" (CR 701.62a, 608.2c): one after the other, the second looking at the two cards then on top.
fn manifest_dread_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    manifest_dread::controller_manifests_dread(g, item)?;
    manifest_dread::controller_manifests_dread(g, item)
}

/// "Whenever a face-down creature you control enters" (CR 603.6a, 708.3): it entered face down, however it was put there.
fn face_down_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::EnteredFaceDown { permanent, controller, .. } if *controller == me.controller && q.chars(*permanent).is(CardType::Creature) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, manifest_dread_twice, "When this enchantment enters, manifest dread twice."),
        triggered(
            when_asked(EventMask::ENTERED_FACE_DOWN, face_down_creature_you_control_enters),
            |g, item| effects::draw(g, item, 1),
            "Whenever a face-down creature you control enters, draw a card.",
        ),
    ],
    ..oracle::THEY_CAME_FROM_THE_PIPES
};

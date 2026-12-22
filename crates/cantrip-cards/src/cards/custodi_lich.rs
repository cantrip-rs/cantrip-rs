use cantrip_api::*;
use cantrip_mechanics::{effects, target_player_sacrifices_a_creature, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Whenever you become the monarch" (CR 726.1): the trigger watches for the monarch to become the Lich's controller, read as the
/// event happens, so an opponent becoming the monarch does not match. A monarch change to the controller that happens while the
/// Lich is on the battlefield (its own ETB) does match, because the Lich is on the battlefield then.
fn you_became_the_monarch(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameMonarch { player } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch."),
        triggered(
            when_asked(EventMask::BECAME_MONARCH, you_became_the_monarch),
            target_player_sacrifices_a_creature,
            "Whenever you become the monarch, target player sacrifices a creature of their choice.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::CUSTODI_LICH
};

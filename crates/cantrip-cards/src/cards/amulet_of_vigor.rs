use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control enters tapped" (CR 603.6a): any permanent, this Amulet included.
fn permanent_you_control_enters_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::entering_tapped_under_your_control(q, me, event, |_, _| true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, permanent_you_control_enters_tapped),
        effects::untap_the_subject,
        "Whenever a permanent you control enters tapped, untap it.",
    )],
    ..oracle::AMULET_OF_VIGOR
};

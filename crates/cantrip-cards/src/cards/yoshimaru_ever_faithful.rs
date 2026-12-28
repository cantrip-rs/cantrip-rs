use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

/// "Whenever another legendary permanent you control enters" (CR 603.6a, 205.4a): any permanent under its controller's
/// control that is legendary as it enters, a token or a land too, the source itself not.
fn another_legendary_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source
                && to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).supertypes.legendary =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// Partner (CR 702.124) is a deck construction matter: nothing for the card to do in the game.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_legendary_permanent_you_control_enters),
        plus_one_counter_on_this,
        "Whenever another legendary permanent you control enters, put a +1/+1 counter on Yoshimaru.",
    )],
    ..oracle::YOSHIMARU_EVER_FAITHFUL
};

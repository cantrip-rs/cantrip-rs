use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more permanents you control leave the battlefield" (CR 603.6c, 603.10a): a permanent under your control as it
/// last was on the battlefield, to whichever zone it went, this one included. Each departure is its own event; `.once_per_batch()`
/// makes the ones that left together one trigger (CR 603.2c).
fn permanent_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. } if from.is(ZoneKind::Battlefield) && q.controller(*old) == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, permanent_you_control_leaves),
        effects::scry_one,
        "Whenever one or more permanents you control leave the battlefield, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
    )
    .once_per_batch()],
    ..oracle::NEFARIOUS_IMP
};

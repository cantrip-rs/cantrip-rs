use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever another permanent you control enters" (CR 603.6a): any permanent but the Altar, under its controller's control as it
/// is on the battlefield.
fn another_permanent_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if *new != me.source && to.is(ZoneKind::Battlefield) && q.controller(*new) == me.controller =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_permanent_you_control_enters),
        effects::each_opponent_mills::<1>,
        "Whenever another permanent you control enters, each opponent mills a card.",
    )],
    ..oracle::ALTAR_OF_THE_BROOD
};

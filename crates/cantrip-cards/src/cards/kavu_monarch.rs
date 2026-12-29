use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Kavu enters" (CR 603.6a, 109.2): a Kavu under any player's control, a creature or not, other than this one.
fn another_kavu_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::of_subtype_enters::<{ lands::sub(Subtype::Kavu) }>(q, me, event)
        .filter(|_| !matches!(event, Event::ZoneChange { new, .. } if *new == me.source))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Kavu) }>,
        statics::have_trample,
        "Kavu creatures have trample.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_kavu_enters),
        effects::plus_one_counter_on_this,
        "Whenever another Kavu enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::KAVU_MONARCH
};

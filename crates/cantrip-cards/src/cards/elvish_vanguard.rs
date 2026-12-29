use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Elf enters" (CR 603.6a, 109.2): an Elf of any player's, a creature or not, other than this one.
fn another_elf_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::of_subtype_enters::<{ lands::sub(Subtype::Elf) }>(q, me, event)
        .filter(|_| !matches!(event, Event::ZoneChange { new, .. } if *new == me.source))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_elf_enters),
        plus_one_counter_on_this,
        "Whenever another Elf enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ELVISH_VANGUARD
};

use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice Kingpin or another creature" (CR 701.21a, 603.10a): Kingpin itself, whatever it was as it left the
/// battlefield, or a creature.
fn you_sacrifice_this_or_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if *old == me.source => triggers::you_sacrifice_a_permanent(q, me, event),
        _ => triggers::you_sacrifice_a_creature(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, you_sacrifice_this_or_a_creature),
        tokens::create_two_treasures,
        "Whenever you sacrifice Kingpin or another creature, create two Treasure tokens. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::KINGPIN_WILSON_FISK
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

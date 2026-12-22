use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature with shadow dies" (CR 700.4, 603.10a, 702.28): a creature that had shadow as it last was on the battlefield,
/// Dauthi Ghoul itself included.
fn shadow_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::dying(q, me.source, triggers::Which::A, event, targets::has_shadow_creature)?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, shadow_creature_dies),
        effects::plus_one_counter_on_this,
        "Whenever a creature with shadow dies, put a +1/+1 counter on this creature.",
    )],
    ..oracle::DAUTHI_GHOUL
};

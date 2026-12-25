use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When MACH-1 enters and whenever you gain life" (CR 603.2, 603.6a): one ability for both events, so "only once each turn" is one
/// limit for the two together.
fn enters_or_you_gain_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::you_gain_life(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::LIFE_CHANGE.0), enters_or_you_gain_life),
        |g, item| effects::surveil(g, item, 1),
        "When MACH-1 enters and whenever you gain life, surveil 1. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..oracle::MACH_1_SWOOPING_SCOUNDREL
};

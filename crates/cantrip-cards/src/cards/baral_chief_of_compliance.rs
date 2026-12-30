use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers::yours_counters_a_spell};
use cantrip_oracle as oracle;

/// "Instant and sorcery spells you cast cost {1} less to cast." (CR 601.2f, 118.7a). "Whenever a spell or ability you control
/// counters a spell, you may draw a card. If you do, discard a card." (CR 701.6a, 118.12)
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[triggered(
        when_asked(EventMask::COUNTERED, yours_counters_a_spell),
        effects::may_draw_then_discard,
        "Whenever a spell or ability you control counters a spell, you may draw a card. If you do, discard a card.",
    )],
    ..oracle::BARAL_CHIEF_OF_COMPLIANCE
};

use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Instant and sorcery spells you cast cost {1} less to cast." (CR 601.2f): the total cost of each such spell is reduced by {1} as it
/// is cast, the same reduction Goblin Electromancer prints. "Whenever you cast an instant or sorcery spell, this creature gets +2/+0
/// until end of turn." (CR 603.2): each such spell's trigger adds its own +2/+0, and they stack.
pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::this_gets::<2, 0>,
        "Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.",
    )],
    ..oracle::STORM_SKREELIX
};

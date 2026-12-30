use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other creatures you control with counters on them" (CR 122.1, 613.1f): any kind of counter, read afresh as layers
/// apply.
fn other_creatures_you_control_with_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && q.state().obj(affected).has_counters()
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_creatures_you_control_with_counters,
        statics::have_flying_and_haste,
        "The Will of the Hive Mind \u{2014} Other creatures you control with counters on them have flying and haste.",
    )],
    ..oracle::WINGED_HIVE_TYRANT
};

use cantrip_api::*;
use cantrip_mechanics::statics::have_lifelink;
use cantrip_oracle as oracle;

/// "Creatures blocking or blocked by this creature have lifelink." (CR 509.1g-h, 613.1f): the affected creature is one of
/// the creatures blocking the source or that the source is blocking, as the blocks stand as the earlier layers leave them.
fn creature_blocking_or_blocked_by_source(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _so_far: &Chars) -> bool {
    view.state().blocks.iter().any(|b| (b.blocker == source && b.attacker == affected) || (b.attacker == source && b.blocker == affected))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        creature_blocking_or_blocked_by_source,
        have_lifelink,
        "Creatures blocking or blocked by this creature have lifelink.",
    )],
    ..oracle::ALMS_BEAST
};

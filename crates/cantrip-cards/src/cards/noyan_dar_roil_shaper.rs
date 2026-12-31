use cantrip_api::*;
use cantrip_mechanics::triggers::INSTANT_OR_SORCERY_YOU_CAST;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// Noyan Dar, Roil Shaper: "Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target land you control.
/// If you do, that land becomes a 0/0 Elemental creature with haste that's still a land" (CR 603.2). The trigger is a cast, so a copy of
/// a spell does not trigger it, and the ability resolves before the spell that caused it (the Oracle rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        INSTANT_OR_SORCERY_YOU_CAST,
        lands::may_put_counters_on_target_land_to_animate_it::<3>,
        "Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::NOYAN_DAR_ROIL_SHAPER
};

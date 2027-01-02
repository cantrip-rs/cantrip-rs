use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// Cyclone Sire: "When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a
/// 0/0 Elemental creature with haste that's still a land" (CR 603.10a). Flying is printed in its keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        lands::may_put_counters_on_target_land_to_animate_it::<3>,
        "When this creature dies, you may put three +1/+1 counters on target land you control. If you do, that land becomes a 0/0 Elemental creature with haste that's still a land.",
    )
    .targets(&[targets::LAND_YOU_CONTROL])],
    ..oracle::CYCLONE_SIRE
};

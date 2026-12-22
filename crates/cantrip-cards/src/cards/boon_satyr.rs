use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// Bestow {3}{G}{G} (CR 702.103): as an Aura, the enchanted creature gets +4/+2 (CR 613.4c). Its printed Flash (CR 702.8a) is the
/// card's own, so it is kept as it is.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::BOON_SATYR);

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<4, 2>,
        "Enchanted creature gets +4/+2.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{G}{G}"),
    ..oracle::BOON_SATYR
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];

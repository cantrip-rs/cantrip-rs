use cantrip_api::*;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::statics::your_creatures;
use cantrip_oracle as oracle;

/// "Legendary creatures you control" (CR 205.4a): the creatures its controller controls that are legendary as the earlier
/// layers made them, so a copy effect (CR 613.1a) or a type-changing effect (CR 613.1d) that adds or removes the supertype counts.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, your_legendary_creatures, plus_pt::<2, 2>, "Legendary creatures you control get +2/+2."),
    ],
    ..oracle::DAY_OF_DESTINY
};

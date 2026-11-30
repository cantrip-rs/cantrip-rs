use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, plus_pt, your_creatures};
use cantrip_oracle as oracle;

/// "Legendary creatures you control" (CR 205.4a): the creatures its controller controls that are legendary as the earlier
/// layers made them, so a copy effect (CR 613.1a) or a type-changing effect (CR 613.1d) that adds or removes the supertype counts.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && your_creatures(q, source, affected, so_far)
}

/// "Creatures you control have haste." (CR 702.10b, a keyword granted in layer 6, CR 613.1f) and "Legendary creatures you control
/// get +1/+0." (layer 7c, CR 613.4c): two static abilities, each its own continuous effect (CR 604.1).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, your_creatures, have_haste, "Creatures you control have haste."),
        static_ability(Layer::PtModify, your_legendary_creatures, plus_pt::<1, 0>, "Legendary creatures you control get +1/+0."),
    ],
    ..oracle::RISING_OF_THE_DAY
};

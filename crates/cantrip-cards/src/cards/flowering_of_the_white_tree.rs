use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt, your_creatures};
use cantrip_mechanics::triggers::ward;
use cantrip_oracle as oracle;

/// "Legendary creatures you control" (CR 205.4a): the creatures its controller controls that are legendary as the earlier
/// layers made them, so a copy effect (CR 613.1a) or a type-changing effect (CR 613.1d) that adds or removes the supertype counts.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && your_creatures(q, source, affected, so_far)
}

/// "Nonlegendary creatures you control": the creatures its controller controls that are not legendary as the earlier layers made them.
fn your_nonlegendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !so_far.supertypes.legendary && your_creatures(q, source, affected, so_far)
}

/// "Legendary creatures you control get +2/+1 and have ward {1}." One static ability in two layers (CR 613.6): ward in layer 6
/// (CR 613.1f, 702.21) and +2/+1 in layer 7c (CR 613.4c), to the same objects. Each affected creature has a ward ability of its
/// own (CR 113.2c, `statics::grant_delayed_ability`). "Nonlegendary creatures you control get +1/+1." is a second static ability
/// (CR 604.1), layer 7c.
pub static CARD: CardDef = CardDef {
    delayed: &[ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)")],
    statics: &[
        static_ability(Layer::Ability, your_legendary_creatures, grant_delayed_ability, "Legendary creatures you control have ward {1}."),
        static_ability(Layer::PtModify, your_legendary_creatures, plus_pt::<2, 1>, "Legendary creatures you control get +2/+1.").continues(),
        static_ability(Layer::PtModify, your_nonlegendary_creatures, plus_pt::<1, 1>, "Nonlegendary creatures you control get +1/+1."),
    ],
    ..oracle::FLOWERING_OF_THE_WHITE_TREE
};

use cantrip_api::*;
use cantrip_mechanics::myriad;
use cantrip_mechanics::statics::{has_delayed_ability, your_artifact_creatures};
use cantrip_oracle as oracle;

/// "Nonlegendary artifact creatures you control" (CR 205.4a): as the layers before this one have them.
fn your_nonlegendary_artifact_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_artifact_creatures(q, source, affected, so_far) && !so_far.supertypes.legendary
}

/// Myriad is a triggered ability (CR 702.116a), given to each such creature in layer 6 (CR 613.1f); each instance triggers
/// separately (CR 702.116b). The Squadron prints no myriad of its own: it has it from this, as long as it is a nonlegendary artifact
/// creature (the ruling). `myriad::EXILE` is the first `delayed` ability, where the ability that makes the tokens looks for it.
pub static CARD: CardDef = CardDef {
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        your_nonlegendary_artifact_creatures,
        has_delayed_ability::<1>,
        "Nonlegendary artifact creatures you control have myriad. (Whenever a creature with myriad attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)",
    )],
    ..oracle::CYBERMEN_SQUADRON
};

use cantrip_api::*;
use cantrip_mechanics::myriad;
use cantrip_mechanics::statics::{has_delayed_ability, your_creatures};
use cantrip_oracle as oracle;

/// Myriad is a triggered ability (CR 702.116a), given to each creature in layer 6 (CR 613.1f). `myriad::EXILE` is the first
/// `delayed` ability, where the ability that makes the tokens looks for it.
pub static CARD: CardDef = CardDef {
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures,
        has_delayed_ability::<1>,
        "Creatures you control have myriad. (Whenever a creature with myriad attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)",
    )],
    ..oracle::LEGION_LOYALTY
};

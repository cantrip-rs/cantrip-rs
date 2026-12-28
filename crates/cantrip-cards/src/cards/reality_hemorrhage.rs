use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Reality Hemorrhage deals 2 damage to any target." (CR 115.1, 120.3): one target from the whole set a spell may take - either
/// player, or any creature, planeswalker or battle on either side - gaining 2 damage as the spell resolves, the amount fixed
/// by the card's text and scaled by nothing. Devoid is colorless (CR 702.114a).
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    ..oracle::REALITY_HEMORRHAGE
};

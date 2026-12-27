use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "For any number of opponents, destroy target nonland permanent that player controls." (CR 601.2c, 608.2b): one slot for
/// each opponent, at most one target in each, every one still legal destroyed at once.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::UP_TO_ONE_NONLAND_PERMANENT_OF_EACH_OPPONENT], effects::destroy_each_target),
    ..oracle::WINDGRACES_JUDGMENT
};

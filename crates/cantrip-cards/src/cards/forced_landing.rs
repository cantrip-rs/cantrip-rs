use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put target creature with flying on the bottom of its owner's library" (CR 400.3): the shared put-on-the-bottom
/// (`library::put_first_target_on_the_bottom`), the target a creature with flying.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], library::put_first_target_on_the_bottom),
    ..oracle::FORCED_LANDING
};

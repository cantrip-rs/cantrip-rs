use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put target creature with power 4 or greater on the bottom of its owner's library" (CR 400.3): the shared put-on-the-bottom
/// (`library::put_first_target_on_the_bottom`), the target a creature with power 4 or greater.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_POWER_4_OR_GREATER], library::put_first_target_on_the_bottom),
    ..oracle::ETERNAL_ISOLATION
};

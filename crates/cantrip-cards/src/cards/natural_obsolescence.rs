use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Put target artifact on the bottom of its owner's library" (CR 400.3): the shared put-on-the-bottom
/// (`library::put_first_target_on_the_bottom`), the target an artifact.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT], library::put_first_target_on_the_bottom),
    ..oracle::NATURAL_OBSOLESCENCE
};

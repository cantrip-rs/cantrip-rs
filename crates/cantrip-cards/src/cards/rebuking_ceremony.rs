use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT.between(2, 2)], library::put_targets_on_top_of_their_owners_libraries),
    ..oracle::REBUKING_CEREMONY
};

use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "The owner of target nonland permanent puts it on their choice of the top or bottom of their library" (CR 401.4, 108.3): the
/// owner chooses (`library::owner_puts_first_target_on_top_or_bottom`); a merged permanent's cards go together.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], library::owner_puts_first_target_on_top_or_bottom),
    ..oracle::RUN_OUT_OF_TOWN
};

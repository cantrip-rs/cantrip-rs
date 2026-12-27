use cantrip_api::*;
use cantrip_mechanics::{copy, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], copy::create_token_copy_of_target),
    // "You may cast this spell as though it had flash if it targets a permanent you control." (CR 601.3b, 702.8)
    flash_if_targets: Some(targets::permanent_you_control_filter),
    ways: &[flashback::way(cost("{4}{U}{U}"), "Flashback {4}{U}{U}")],
    ..oracle::FLASH_PHOTOGRAPHY
};

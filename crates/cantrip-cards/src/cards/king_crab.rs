use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{U}, {T}: Put target green creature on top of its owner's library." (CR 400.3). The colour is read when the ability is
/// put on the stack and again as it resolves (CR 608.2b), so a creature that stopped being green is not put on top.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}, {T}"), effects::put_first_target_on_top_of_library, "{1}{U}, {T}: Put target green creature on top of its owner's library.")
        .targets(&[targets::creature_of_color::<{ Color::Green as u8 }>()])],
    ..oracle::KING_CRAB
};

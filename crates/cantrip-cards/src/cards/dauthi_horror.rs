use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "This creature can't be blocked by white creatures" (CR 509.1b).
pub static CARD: CardDef = CardDef {
    block_rules: &[combat::cant_be_blocked_by_color::<{ Color::White as u8 }>],
    ..oracle::DAUTHI_HORROR
};

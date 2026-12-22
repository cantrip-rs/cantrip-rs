use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// The nightbound face: "This creature can't be blocked by creatures with power 2 or less." Nightbound is the core's, read from the card's JSON.
pub static BACK: CardDef = CardDef {
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::RIPHOOK_RAIDER
};

/// The daybound face is a vanilla 4/4; daybound and nightbound are the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    back: Some(&BACK),
    ..oracle::HOOKHAND_MARINER
};

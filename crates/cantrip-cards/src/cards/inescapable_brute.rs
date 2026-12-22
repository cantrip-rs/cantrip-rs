use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "This creature must be blocked if able." (CR 509.1c). Its wither is a keyword read from the content JSON.
pub static CARD: CardDef = CardDef {
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    ..oracle::INESCAPABLE_BRUTE
};

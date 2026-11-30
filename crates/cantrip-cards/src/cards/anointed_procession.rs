use cantrip_api::*;
use cantrip_mechanics::replacements::DOUBLE_TOKENS;
use cantrip_oracle as oracle;

/// "If an effect would create one or more tokens under your control, it creates twice that many of those tokens
/// instead." (CR 111.1, 614.1a)
pub static CARD: CardDef = CardDef { replacements: &[DOUBLE_TOKENS], ..oracle::ANOINTED_PROCESSION };

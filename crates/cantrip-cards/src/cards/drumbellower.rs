use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Untap all creatures you control during each other player's untap step" (CR 502.3, 611.3a): every creature its controller
/// controls untaps in each other player's untap step, as that player's permanents untap; their lands and other permanents don't.
pub static CARD: CardDef = CardDef { untap_in_others_untap_steps: &[statics::creature_you_control], ..oracle::DRUMBELLOWER };

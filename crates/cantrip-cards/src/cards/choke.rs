use cantrip_api::*;
use cantrip_mechanics::{lands, targets::filters};
use cantrip_oracle as oracle;

/// "Islands don't untap during their controllers' untap steps." (CR 502.3, 613.1d): every player's Islands, basic or not, read through
/// this card's words (CR 612).
pub static CARD: CardDef = CardDef { untap_bans: &[filters::land_type::<{ lands::sub(Subtype::Island) }>], ..oracle::CHOKE };

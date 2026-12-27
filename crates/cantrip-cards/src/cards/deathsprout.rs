use cantrip_api::*;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.8a,
/// 701.23, 701.24)
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], lands::destroy_first_target_then_search_basic_land_tapped), ..oracle::DEATHSPROUT };

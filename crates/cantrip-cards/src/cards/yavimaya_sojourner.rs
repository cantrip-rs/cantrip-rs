use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Domain \u{2014} This spell costs {1} less to cast for each basic land type among lands you control." (CR 601.2f, 118.7a).
pub static CARD: CardDef = CardDef { own_cost_changes: &[domain::less_per_type::<1>], ..oracle::YAVIMAYA_SOJOURNER };

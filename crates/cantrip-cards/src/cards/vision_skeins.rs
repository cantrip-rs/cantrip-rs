use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each player draws two cards." (CR 121.1, 121.2c)
pub static CARD: CardDef = CardDef { spell: spell(&[], effects::each_player_draws::<2>), ..oracle::VISION_SKEINS };

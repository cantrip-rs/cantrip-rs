use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::each_player_draws_then_discards_at_random::<3, 3>), ..oracle::BURNING_INQUIRY };

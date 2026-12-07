use cantrip_api::*;
use cantrip_mechanics::keep_creatures::each_player_keeps_creatures_of_total_power_four;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], each_player_keeps_creatures_of_total_power_four), ..oracle::DESTINED_CONFRONTATION };

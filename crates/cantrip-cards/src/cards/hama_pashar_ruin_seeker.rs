use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { additional_triggers: &[statics::room_of_a_dungeon_you_own_triggers_again], ..oracle::HAMA_PASHAR_RUIN_SEEKER };

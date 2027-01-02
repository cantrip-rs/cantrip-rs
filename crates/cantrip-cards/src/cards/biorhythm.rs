use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { spell: spell(&[], effects::each_life_total_becomes_their_creature_count), ..oracle::BIORHYTHM };

use cantrip_api::*;
use cantrip_mechanics::untap;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef { untap_limits: &[untap::PLAYERS_UNTAP_ONE_CREATURE], ..oracle::STOIC_ANGEL };

use cantrip_api::*;
use cantrip_oracle as oracle;

/// Hedron Crawler is an artifact creature, not a land: its only mana ability is the "{T}: Add {C}." printed on the card.
pub static CARD: CardDef = CardDef { abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")], ..oracle::HEDRON_CRAWLER };

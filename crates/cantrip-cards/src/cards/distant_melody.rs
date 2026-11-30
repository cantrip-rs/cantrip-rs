use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Choose a creature type. Draw a card for each permanent you control of that type." (CR 608.2d, 608.2c, 205.3d,
/// 121.2a): identical to Harmonized Crescendo's spell - the type chosen as the spell resolves, then every permanent you
/// control of it counted, a Kindred one included (the card's ruling), and that many drawn in one instruction. (Its
/// convoke is a characteristic of that card, not of the effect.)
pub static CARD: CardDef = CardDef { spell: super::harmonized_crescendo::CARD.spell, ..oracle::DISTANT_MELODY };

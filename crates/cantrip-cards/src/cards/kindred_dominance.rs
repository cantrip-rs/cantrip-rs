use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Choose a creature type. Destroy all creatures that aren't of the chosen type." (CR 608.2d, 701.8a): identical to
/// Kindred Judgment - the type chosen as the spell resolves, every creature not of it destroyed together.
pub static CARD: CardDef = CardDef { spell: super::kindred_judgment::CARD.spell, ..oracle::KINDRED_DOMINANCE };

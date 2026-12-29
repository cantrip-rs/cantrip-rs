use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// "This creature can't be blocked" is its printed keyword (CR 509.1b). Morph {2}{U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    ..oracle::MYSTIC_OF_THE_HIDDEN_WAY
};

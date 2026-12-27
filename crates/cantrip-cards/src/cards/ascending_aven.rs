use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// "Flying. This creature can block only creatures with flying" (CR 702.9a, 509.1b): the block restriction is the keyword the engine
/// reads, as Belbe's Percher prints it. Morph {2}{U} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CanBlockOnlyCreaturesWithFlying]),
    ways: &[morph::way(Cost::mana(mana("{2}{U}")), "Morph {2}{U}")],
    ..oracle::ASCENDING_AVEN
};

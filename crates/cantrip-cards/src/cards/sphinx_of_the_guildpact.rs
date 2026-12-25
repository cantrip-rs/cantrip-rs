use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Hexproof from monocolored" (CR 702.11d): a colorless spell or source is not monocolored (the ruling).
    hexproof_from: HexproofFrom::MONOCOLORED,
    // A characteristic-defining ability (CR 604.3, 105.2): it works in every zone (the ruling), in layer 5.
    statics: &[characteristic_defining(Layer::Color, statics::all_colors, "Sphinx of the Guildpact is all colors.")],
    ..oracle::SPHINX_OF_THE_GUILDPACT
};

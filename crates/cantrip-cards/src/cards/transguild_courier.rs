use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // A characteristic-defining ability (CR 604.3, 105.2): it works in every zone (the ruling), in layer 5.
    statics: &[
        characteristic_defining(Layer::Color, statics::all_colors, "Transguild Courier is all colors."),
    ],
    ..oracle::TRANSGUILD_COURIER
};

use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Transguild Courier is all colors": a characteristic-defining ability (CR 604.3, 105.2), so it works in every
/// zone (the ruling), in layer 5.
fn all_colors(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet(0x1f);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(Layer::Color, all_colors, "Transguild Courier is all colors."),
    ],
    ..oracle::TRANSGUILD_COURIER
};

use cantrip_api::*;
use cantrip_mechanics::{statics, vivid::colors_in_layers};
use cantrip_oracle as oracle;

/// "This creature has protection from each color among permanents you control" (CR 702.16h, 105.2): each color that a permanent
/// its controller controls is, as the protection is judged. "You" is this creature's controller (CR 109.5).
fn protection_from_each_color_among_your_permanents(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let colors = colors_in_layers(q, q.controller(source));
    chars.protection = ColorSet(chars.protection.0 | colors.0);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        protection_from_each_color_among_your_permanents,
        "This creature has protection from each color among permanents you control.",
    )],
    ..oracle::EMPTY_SHRINE_KANNUSHI
};

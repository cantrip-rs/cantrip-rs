use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "All creatures are black" (CR 105.3, 613.1e, layer 5): every creature on the battlefield, as the earlier layers made it, is
/// black and only black, the color read through the words of this enchantment's text (CR 612.2).
fn all_creatures_are_black(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = ColorSet::of(q.words(source).color(Color::Black));
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Color, statics::all_creatures, all_creatures_are_black, "All creatures are black.")],
    ..oracle::DARKEST_HOUR
};

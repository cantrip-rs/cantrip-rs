use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::{statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature ... has protection from each color. This effect doesn't remove Auras." (CR 702.16a, 702.16n, 613.1f): no
/// color word to change (CR 612.2).
fn protection_from_each_color(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let colors = Color::ALL.into_iter().fold(ColorSet::NONE, ColorSet::with);
    chars.protect_sparing(colors, TypeSet::NONE, Spares::Auras);
}

const TEXT: &str = "Enchanted creature gets +2/+2 and has protection from each color. This effect doesn't remove Auras.";

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // One effect in two layers (CR 613.6).
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_each_color, TEXT),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::SPECTRA_WARD
};

use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Multicolored spells you cast have convoke" (CR 702.51a, 105.2b): a spell of two or more colors the creature's controller casts,
/// judged as it is cast.
fn multicolored_spells_you_cast_have_convoke(q: &dyn Query, source: ObjectId, caster: PlayerId, spell: ObjectId) -> PayWith {
    if q.controller(source) == caster && q.chars(spell).colors.iter().count() >= 2 {
        PayWith { convoke: true, ..PayWith::NONE }
    } else {
        PayWith::NONE
    }
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::Color, statics::all_colors, "Fallaji Wayfarer is all colors.")],
    grants_pay_with: &[multicolored_spells_you_cast_have_convoke],
    ..oracle::FALLAJI_WAYFARER
};

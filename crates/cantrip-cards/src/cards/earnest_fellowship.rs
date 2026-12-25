use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature has protection from each of its colors" (CR 702.16a, 105.2c, layer 6): protection from each colour the creature
/// has at this point of the layers, so a colour change (layer 5) is followed and a colourless creature gets none (CR 105.2c).
fn from_each_of_its_colors(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.protection = ColorSet(chars.protection.0 | chars.colors.0);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::all_creatures,
        from_each_of_its_colors,
        "Each creature has protection from each of its colors.",
    )],
    ..oracle::EARNEST_FELLOWSHIP
};

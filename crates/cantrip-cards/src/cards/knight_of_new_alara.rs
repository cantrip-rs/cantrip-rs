use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each other multicolored creature you control" (CR 105.2b): two or more colors, as the earlier layers leave them.
fn other_multicolored_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.colors.iter().count() >= 2 && statics::other_creatures_you_control(q, source, affected, so_far)
}

/// "+1/+1 for each of its colors" (CR 613.4c, layer 7c).
fn plus_one_for_each_of_its_colors(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let n = chars.colors.iter().count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_multicolored_creatures_you_control,
        plus_one_for_each_of_its_colors,
        "Each other multicolored creature you control gets +1/+1 for each of its colors.",
    )],
    ..oracle::KNIGHT_OF_NEW_ALARA
};

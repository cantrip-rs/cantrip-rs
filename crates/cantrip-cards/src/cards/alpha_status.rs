use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 for each other creature on the battlefield that shares a creature type with it."
/// (CR 613.4c, layer 7c; CR 205.3m): `statics::other_creatures_sharing_a_creature_type`, twice over, whoever controls them.
fn plus_two_per_other_creature_sharing_a_type(q: &dyn LayerQuery, _: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let n = 2 * statics::other_creatures_sharing_a_creature_type(q, creature);
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability_for_each(
        Layer::PtModify,
        attached_object,
        plus_two_per_other_creature_sharing_a_type,
        "Enchanted creature gets +2/+2 for each other creature on the battlefield that shares a creature type with it.",
    )],
    ..oracle::ALPHA_STATUS
};

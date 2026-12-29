use cantrip_api::*;
use cantrip_mechanics::{face_down, morph, statics};
use cantrip_oracle as oracle;

/// "+2/+2 for each face-down creature on the battlefield" (CR 613.4c): added to the power and toughness the layers before gave it, and
/// counting creatures whoever controls them.
fn plus_two_two_for_each_face_down_creature(q: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    let bonus = 2 * face_down::creatures_on_the_battlefield_in_layers(q);
    chars.power = chars.power.map(|power| power + bonus);
    chars.toughness = chars.toughness.map(|toughness| toughness + bonus);
}

/// Morph {3}{G} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{G}")), "Morph {3}{G}")],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_two_two_for_each_face_down_creature,
        "This creature gets +2/+2 for each face-down creature on the battlefield.",
    )],
    ..oracle::PRIMAL_WHISPERER
};

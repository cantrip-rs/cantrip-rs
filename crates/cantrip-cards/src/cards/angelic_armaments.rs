use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{also_a, have_flying, plus_pt};
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "... is a white Angel in addition to its other colors and types" (CR 105.2, 613.1e, layer 5): the colour white is added to
/// the colours it has, read through the card's words (CR 612.2) so a text-changing effect keeps it; the Angel subtype is layer 4,
/// `also_a`.
fn also_white(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.colors = chars.colors.with(view.words(source).color(Color::White));
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{4}"), "Equip {4}")],
    statics: &[
        static_ability(Layer::Type, attached_object, also_a::<{ lands::sub(Subtype::Angel) }>, "Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors and types."),
        static_ability(Layer::Color, attached_object, also_white, "Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors and types.").continues(),
        static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors and types.").continues(),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors and types.").continues(),
    ],
    ..oracle::ANGELIC_ARMAMENTS
};

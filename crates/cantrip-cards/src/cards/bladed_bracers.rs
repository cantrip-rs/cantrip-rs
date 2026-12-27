use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_oracle as oracle;

/// "As long as equipped creature is a Human or an Angel" (CR 613.1f, 612.2): the equipped creature, as the layers before layer 6
/// left it, is a Human or an Angel, both read through the words of this card's text.
fn equipped_human_or_angel(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far)
        && (so_far.has_subtype(view.words(source).subtype(Subtype::Human)) || so_far.has_subtype(view.words(source).subtype(Subtype::Angel)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{2}"), "Equip {2}")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1."),
        static_ability(
            Layer::Ability,
            equipped_human_or_angel,
            have_vigilance,
            "As long as equipped creature is a Human or an Angel, it has vigilance.",
        ),
    ],
    ..oracle::BLADED_BRACERS
};

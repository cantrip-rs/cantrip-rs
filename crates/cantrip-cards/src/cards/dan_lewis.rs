use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

const ARTIFACTS_ARE_EQUIPMENT: &str =
    "Noncreature, non-Equipment artifacts you control are Equipment in addition to their other types and have \"Equipped creature gets +1/+0\" and equip {1}.";

/// "Noncreature, non-Equipment artifacts you control" (CR 205.2, 205.3g), judged on what the effects applied before this one made
/// each object.
fn your_other_artifacts(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_artifacts(q, source, affected, so_far) && !so_far.is(CardType::Creature) && !so_far.has_subtype(Subtype::Equipment)
}

/// Layer 4 (CR 613.1d): the artifact type Equipment added; they keep every type and ability they have.
fn equipment_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(Subtype::Equipment);
}

/// Layer 6 (CR 613.1f): both abilities, this card's `delayed` ones, in their printed order.
fn grant_both(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let card = view.text_of(source);
    for index in 0..2 {
        if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
            chars.abilities[slot] = Some(AbilityRef::delayed(card, index));
        }
    }
}

pub static CARD: CardDef = CardDef {
    delayed: &[
        granted_static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 0>, "Equipped creature gets +1/+0"),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[
        static_ability(Layer::Type, your_other_artifacts, equipment_too, ARTIFACTS_ARE_EQUIPMENT),
        // CR 613.6: the effect that began in layer 4 applies to the same artifacts in layer 6.
        static_ability(Layer::Ability, statics::itself, grant_both, ARTIFACTS_ARE_EQUIPMENT).continues(),
    ],
    ..oracle::DAN_LEWIS
};

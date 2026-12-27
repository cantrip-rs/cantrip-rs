use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, equip_quality};
use cantrip_mechanics::{lands, statics, targets, tokens, triggers};
use cantrip_oracle as oracle;

const TREASURES_ARE_EQUIPMENT: &str = "Treasures you control are Equipment in addition to their other types and have \"Equipped creature gets +2/+0,\" equip Pirate {1}, and equip {3}.";

/// "Treasures you control": judged on what the effects applied before this one made each object, the type in the words of this card's
/// text (CR 612.2).
fn your_treasures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.controller(affected) && so_far.has_subtype(q.words(source).subtype(Subtype::Treasure))
}

/// Layer 4 (CR 613.1d): the artifact type Equipment added; they keep every type and ability they have.
fn equipment_too(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(Subtype::Equipment);
}

/// Layer 6 (CR 613.1f): the three abilities, this card's `delayed` ones, in their printed order.
fn grant_all_three(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let card = view.text_of(source);
    for index in 0..3 {
        if let Some(slot) = chars.abilities.iter().position(|a| a.is_none()) {
            chars.abilities[slot] = Some(AbilityRef::delayed(card, index));
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Pirate) }>),
        tokens::create_a_tapped_treasure,
        "Whenever this creature or another Pirate you control enters, create a tapped Treasure token.",
    )],
    delayed: &[
        granted_static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0"),
        equip_quality(mana("{1}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Pirate) }>)], "Equip Pirate {1}"),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Type, your_treasures, equipment_too, TREASURES_ARE_EQUIPMENT),
        // CR 613.6: the effect that began in layer 4 applies to the same Treasures in layer 6.
        static_ability(Layer::Ability, statics::itself, grant_all_three, TREASURES_ARE_EQUIPMENT).continues(),
    ],
    ..oracle::GEMCUTTER_BUCCANEER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];

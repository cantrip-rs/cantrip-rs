use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::{have_first_strike, plus_pt};
use cantrip_oracle as oracle;

/// "When equipped creature transforms" (CR 603.2, 701.27): the creature this Equipment is attached to, as it is now, has transformed.
/// Only this Equipment's own attachment matters; a creature it is not attached to is not what the trigger is about.
fn equipped_creature_transforms(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Transformed { object, .. } if q.attached_to(source) == Some(*object) => Fired::PLAIN,
        _ => None,
    }
}

/// "When equipped creature transforms, transform this Equipment" (CR 701.27a): the Equipment transforms as the trigger resolves; it stays
/// attached to the creature it was on, since a permanent that transforms does not become a new object (CR 701.27c).
const EQUIPPED_CREATURE_TRANSFORMS: Trigger = when(EventMask::TRANSFORMED, equipped_creature_transforms);

pub static BACK: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attached_object, have_first_strike, "Equipped creature gets +3/+3 and has first strike."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Equipped creature gets +3/+3 and has first strike.").continues(),
    ],
    abilities: &[equip(mana("{3}"), "Equip {3}")],
    ..oracle::ASHMOUTH_BLADE
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    abilities: &[triggered(EQUIPPED_CREATURE_TRANSFORMS, effects::transform_self, "When equipped creature transforms, transform this Equipment."), equip(mana("{1}"), "Equip {1}")],
    back: Some(&BACK),
    ..oracle::NEGLECTED_HEIRLOOM
};

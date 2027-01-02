use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "As long as another Aura is attached to enchanted creature" (CR 303.4, 613.1f): the enchanted creature, while any Aura but this
/// one is attached to it, whoever controls it, judged on what the earlier layers made it.
fn enchanted_creature_with_another_aura(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(q, source, affected, so_far)
        && q.state().battlefield().iter().any(|&id| id != source && q.state().obj(id).attached_to == Some(affected) && q.chars(id).has_subtype(Subtype::Aura))
}

fn have_first_strike_and_lifelink(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_first_strike(q, source, chars);
    statics::have_lifelink(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(
            Layer::Ability,
            enchanted_creature_with_another_aura,
            have_first_strike_and_lifelink,
            "As long as another Aura is attached to enchanted creature, it has first strike and lifelink.",
        ),
    ],
    ..oracle::FACE_OF_DIVINITY
};

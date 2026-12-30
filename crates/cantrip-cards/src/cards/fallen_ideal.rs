use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

fn have_flying_and_the_ability(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

/// "Enchanted creature has flying and "Sacrifice a creature: This creature gets +2/+1 until end of
/// turn."" (CR 303.4, 613.1f, 602.2): the enchanted creature has the ability, so its controller activates it, whoever controls this
/// Aura, and may sacrifice that very creature (the ruling).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_DIES, effects::return_what_it_became_to_hand, "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.")],
    delayed: &[ability(
        sacrifice(1, targets::filters::creature),
        effects::pump_self::<2, 1>,
        "Sacrifice a creature: This creature gets +2/+1 until end of turn.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_flying_and_the_ability, "Enchanted creature has flying and \"Sacrifice a creature: This creature gets +2/+1 until end of turn.\""),
    ],
    ..oracle::FALLEN_IDEAL
};

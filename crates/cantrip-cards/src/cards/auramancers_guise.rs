use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "+2/+2 for each Aura attached to it" (CR 613.4c, layer 7c): the Auras attached to the enchanted creature, this one among
/// them (the ruling, 2007-02-01), whoever controls each.
fn plus_two_per_aura_on_the_enchanted_creature(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(creature) = view.state().obj(source).attached_to {
        statics::plus_per_aura_attached::<2, 2>(view, creature, chars);
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    // One effect in two layers (CR 613.6).
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_vigilance, "Enchanted creature has vigilance."),
        static_ability(Layer::PtModify, attached_object, plus_two_per_aura_on_the_enchanted_creature, "Enchanted creature gets +2/+2 for each Aura attached to it.")
            .continues(),
    ],
    ..oracle::AURAMANCERS_GUISE
};

use cantrip_api::*;
use cantrip_mechanics::{attach, aura_swap, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_flying, "Enchanted creature has flying.")],
    abilities: &[aura_swap::aura_swap(
        mana("{2}{U}"),
        "Aura swap {2}{U} ({2}{U}: Exchange this Aura with an Aura card in your hand.)",
    )],
    ..oracle::ARCANUM_WINGS
};

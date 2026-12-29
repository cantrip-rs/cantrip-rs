use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// The draw and the "may" are the Aura's controller's (CR 109.5), who need not control the creature.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::attached_creature_deals_combat_damage_to_an_opponent),
        effects::may_draw_a_card,
        "Whenever enchanted creature deals combat damage to an opponent, you may draw a card.",
    )],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_fear, "Enchanted creature has fear.")],
    ..oracle::SLEEPERS_ROBE
};

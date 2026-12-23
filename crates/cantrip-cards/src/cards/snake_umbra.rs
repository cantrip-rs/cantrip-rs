use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent), effects::may_draw_a_card, "Whenever this creature deals damage to an opponent, you may draw a card.")],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted creature gets +1/+1 and has \"Whenever this creature deals damage to an opponent, you may draw a card.\""),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has \"Whenever this creature deals damage to an opponent, you may draw a card.\"").continues(),
    ],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::SNAKE_UMBRA
};

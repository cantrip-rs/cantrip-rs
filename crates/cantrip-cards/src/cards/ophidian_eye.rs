use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::enchanted_creature_deals_damage_to_an_opponent),
        effects::may_draw_a_card,
        "Whenever enchanted creature deals damage to an opponent, you may draw a card.",
    )],
    enchant: Some(targets::CREATURE),
    ..oracle::OPHIDIAN_EYE
};

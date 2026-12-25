use cantrip_api::*;
use cantrip_mechanics::triggers::{self, creature_you_control_deals_combat_damage_to_player};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::return_first_target_to_hand,
            "When Spider-Man 2099 enters, return up to one target creature to its owner's hand.",
        )
        .targets(&[targets::CREATURE.between(0, 1)]),
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more creatures you control deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    ..oracle::SPIDER_MAN_2099_MIGUEL_OHARA
};

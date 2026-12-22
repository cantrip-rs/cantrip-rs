use cantrip_api::*;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // One draw for each Merfolk and each player it dealt combat damage to (CR 510.2, 603.2): "a Merfolk you control", itself
        // included, since Seafloor Oracle is a Merfolk. The draw is mandatory (CR 121.1).
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Merfolk) }>),
            |g, item| effects::draw(g, item, 1),
            "Whenever a Merfolk you control deals combat damage to a player, draw a card.",
        ),
    ],
    ..oracle::SEAFLOOR_ORACLE
};

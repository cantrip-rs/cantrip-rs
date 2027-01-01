use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::may_draw_a_card,
            "Whenever equipped creature deals combat damage to a player, you may draw a card.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::ROGUES_GLOVES
};

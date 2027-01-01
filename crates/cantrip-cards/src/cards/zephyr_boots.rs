use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::{effects, triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, attached_object, have_flying, "Equipped creature has flying.")],
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::loot,
            "Whenever equipped creature deals combat damage to a player, draw a card, then discard a card.",
        ),
        equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    ..oracle::ZEPHYR_BOOTS
};

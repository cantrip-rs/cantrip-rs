use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature has skulk. Whenever equipped creature deals combat damage to a player, you may draw a card. If you do,
/// discard a card. Equip {2}" (CR 702.118, 702.6, 118.12)
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_skulk, "Equipped creature has skulk.")],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::may_draw_then_discard,
            "Whenever equipped creature deals combat damage to a player, you may draw a card. If you do, discard a card.",
        ),
        attach::equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::SKELETON_KEY
};

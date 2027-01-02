use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, you may cast a spell from your hand without paying its mana cost"
/// (CR 510.2, 603.2, 608.2g, 118.9): the controller may choose any card in their hand that has a way to be cast, then casts it
/// for nothing; the card stays in hand when they decline or cannot cast it (`choose::may_cast_from_hand_free`).
fn may_cast_a_spell_from_hand_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, _| true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        may_cast_a_spell_from_hand_free,
        "Whenever this creature deals combat damage to a player, you may cast a spell from your hand without paying its mana cost.",
    )],
    ..oracle::MAELSTROM_ARCHANGEL
};

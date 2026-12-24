use cantrip_api::*;
use cantrip_mechanics::{combat, top_of_library, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT};
use cantrip_oracle as oracle;

/// "Whenever Daxos deals combat damage to a player, exile the top card of that player's library. You gain life equal to that
/// card's mana value. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to
/// cast that spell" (CR 406.3, 118.9, 601.2, 609.4b): the player is the trigger's subject; a land's mana value is 0, so no life
/// is gained for it. The card may be cast this turn only, by this ability's controller, for its usual costs; a land is not cast.
fn exile_top_card_gain_its_mana_value_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let Some(&top) = top_of_library(g, player, 1).first() else { return Ok(()) };
    let card = g.exile(top);
    g.end_sentence();
    g.gain_life(item.controller, g.mana_value(card) as i32);
    g.end_sentence();
    g.allow_play(card, item.controller, PlayGrant { any_color: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::power_three_or_greater_cant_block],
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        exile_top_card_gain_its_mana_value_and_may_cast_it,
        "Whenever Daxos deals combat damage to a player, exile the top card of that player's library. You gain life equal to that card's mana value. Until end of turn, you may cast that card and you may spend mana as though it were mana of any color to cast that spell.",
    )],
    ..oracle::DAXOS_OF_MELETIS
};

use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

const PAY_OR_LOSE_FIVE: Question =
    Question::new("Pay", "pay {cost} to avoid losing 5 life?", "If you don't, you lose 5 life and the spell's controller gains 5 life", "Pay {cost}", "Don't pay");

/// "Unless target player pays {3}, that player loses 5 life and you gain 5 life." (CR 118.12a, 119.3): the target player
/// is asked whether to pay {3}, and may make mana for it while asked; if they don't, they lose 5 life and you gain 5 life. Nothing
/// happens if the target is no longer legal as the spell resolves (CR 608.2b).
fn unless_target_player_pays_three_loses_five_you_gain_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, player), item.object, Cost::mana(generic(3)), &PAY_OR_LOSE_FIVE)? {
        g.lose_life(player, 5);
        g.gain_life(item.controller, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], unless_target_player_pays_three_loses_five_you_gain_five),
    ..oracle::RHYSTIC_SYPHON
};

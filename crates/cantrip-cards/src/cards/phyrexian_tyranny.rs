use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const PAY_TO_AVOID_LOSING_LIFE: Question = Question::new("LoseLife", "pay {cost} to avoid losing 2 life?", "", "Pay {cost}", "Don't pay");

/// "That player loses 2 life unless they pay {2}" (CR 118.12a, 608.2d, 119.3): the player who drew the card, the trigger's
/// subject, chooses whether to pay as the ability resolves (CR 608.2h); declining, or being unable to pay, they lose 2 life.
/// The trigger fires for each card drawn (the ruling on several draws at once), so each draw is asked separately.
fn lose_2_life_unless_they_pay_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, player), item.object, Cost::mana(generic(2)), &PAY_TO_AVOID_LOSING_LIFE)? {
        g.lose_life(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_DRAWS_A_CARD,
        lose_2_life_unless_they_pay_2,
        "Whenever a player draws a card, that player loses 2 life unless they pay {2}.",
    )],
    ..oracle::PHYREXIAN_TYRANNY
};

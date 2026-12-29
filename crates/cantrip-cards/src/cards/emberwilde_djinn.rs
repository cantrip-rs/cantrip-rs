use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

static PAY_MANA: Question = Question::new(
    "Pay",
    "pay {cost} to gain control of this creature, or choose whether to pay 2 life instead?",
    "",
    "Pay {cost}",
    "Consider paying 2 life",
);

static PAY_LIFE: Question = Question::new("Pay", "pay {cost} to gain control of this creature?", "", "Pay {cost}", "Don't pay");

/// "That player may pay {R}{R} or 2 life. If the player does, they gain control of this creature." (CR 118.12, 611.2a, 613.1b): the
/// player whose upkeep it is, this creature's controller too, for control with no end.
fn may_pay_for_the_djinn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let paid = g.may_pay(g.item_asker(item, player), item.object, cost("{R}{R}"), &PAY_MANA)?
        || g.may_pay(g.item_asker(item, player), item.object, Cost::pay_life(2), &PAY_LIFE)?;
    if paid {
        g.end_sentence();
        g.gain_control(item.object, item.object, player, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        may_pay_for_the_djinn,
        "At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player does, they gain control of this creature.",
    )],
    ..oracle::EMBERWILDE_DJINN
};

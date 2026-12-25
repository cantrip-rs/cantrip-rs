use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY_FOUR: Question = Question::new("PayFour", "pay {cost}?", "Shrouded Serpent's attack ability", "Pay {cost}", "Don't pay");

/// "Whenever this creature attacks, defending player may pay {4}. If that player doesn't, this creature can't be blocked this
/// turn." (CR 508.5, 118.12, 509.1b). The defending player is asked as the trigger resolves. If they don't pay, or have left the
/// game and so can't, the Serpent can't be blocked this turn.
fn defending_player_pays_or_unblockable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let defending = g.defending_player(item.object).filter(|&p| g.state().in_game(p));
    let paid = match defending {
        Some(player) => g.may_pay(g.item_asker(item, player), item.object, Cost::mana(generic(4)), &PAY_FOUR)?,
        None => false,
    };
    if paid {
        return Ok(());
    }
    effects::this_cant_be_blocked_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        defending_player_pays_or_unblockable,
        "Whenever this creature attacks, defending player may pay {4}. If that player doesn't, this creature can't be blocked this turn.",
    )],
    ..oracle::SHROUDED_SERPENT
};

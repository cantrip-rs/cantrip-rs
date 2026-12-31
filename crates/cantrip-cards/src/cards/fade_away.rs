use cantrip_api::*;
use cantrip_mechanics::{chosen_to_sacrifice, players};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} for a creature?",
    "For each creature you don't pay for, you sacrifice a permanent of your choice",
    "Pay {cost}",
    "Stop paying",
)
.no_default();

/// "For each creature, its controller sacrifices a permanent of their choice unless they pay {1}." (CR 101.4, 118.12a,
/// 701.21a, the 2004-10-04 rulings): every player's creatures are counted as this resolves. Then, in turn order from the
/// active player, each pays {1} for as many of theirs as they will, and chooses one permanent for each of the rest; all that
/// were chosen are sacrificed at once. The payments come before the choice, so a chosen permanent can't be spent on a later
/// payment.
fn fade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let creatures: Vec<(PlayerId, u32)> = order
        .iter()
        .map(|&p| (p, g.permanents_of(p).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as u32))
        .collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let count = creatures.iter().find(|&&(p, _)| p == player).map_or(0, |&(_, n)| n);
        let mut paid = 0;
        while paid < count && players::reached(g, player) && g.may_pay(g.item_asker(item, player), item.object, cost("{1}"), &PAY)? {
            paid += 1;
        }
        if paid < count {
            let permanents = g.permanents_of(player);
            chosen.extend(chosen_to_sacrifice(g, player, item.object, count - paid, permanents)?.into_iter().map(|id| (player, id)));
        }
        Ok(())
    })?;
    g.sacrifice_each(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], fade), ..oracle::FADE_AWAY };

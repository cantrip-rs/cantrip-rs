use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// No printed limit: a player may bid more life than they have. Far beyond any life total, and far within what a total can hold.
const MOST: u32 = 1_000_000_000;

const TOP: Question = Question::new("Bid", "top the high bid?", "The high bidder loses life equal to the high bid", "Top it", "Don't bid").no_default();

/// "Each player may bid life for control of target creature. You start the bidding with a bid of 0. In turn order, each player may top
/// the high bid. The bidding ends if the high bid stands. The high bidder loses life equal to the high bid and gains control of the
/// creature." (CR 101.4, 119.3, 611.2a): the turn passes round from the high bidder until it comes back to them with nobody having
/// topped them, so a player who passed may bid again once someone else has. A bid is no payment (CR 119.4), so it may be more than
/// the bidder's life. The control lasts indefinitely.
fn auction(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let (mut bidder, mut bid) = (item.controller, 0);
    'topped: while bid < MOST {
        let others: Vec<PlayerId> = g.state().turn_order_from(bidder).filter(|&player| player != bidder).collect();
        for player in others {
            if effects::ask_may(g, player, item.object, Purpose::Ask(&TOP))? {
                bid = choose::number(g, player, item.object, bid + 1, MOST, "Bid life")?;
                bidder = player;
                continue 'topped;
            }
        }
        break;
    }
    instruction(g, |g| {
        g.lose_life(bidder, bid as i32);
        g.gain_control(item.object, creature, bidder, Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], auction),
    ..oracle::ILLICIT_AUCTION
};

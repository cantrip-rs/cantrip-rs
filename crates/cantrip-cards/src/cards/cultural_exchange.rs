use cantrip_api::*;
use cantrip_mechanics::{choose, exchange, select, targets};
use cantrip_oracle as oracle;

/// "Choose any number of creatures target player controls. Choose the same number of creatures another target player controls. Those players
/// exchange control of those creatures": chosen as the spell resolves, none of them a target. No more can be chosen of the
/// first player's than the second one has, as the same number must be chosen of theirs (CR 608.2d). With either player an
/// illegal target there is no exchange (CR 701.12a).
fn trade_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [a, b] = targets::legal_players(g, item)[..] else { return Ok(()) };
    let you = item.controller;
    let creatures = |g: &dyn Game, player| g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect::<Vec<_>>();
    let (from_a, from_b) = (creatures(g, a), creatures(g, b));
    let most = from_a.len().min(from_b.len()) as u32;
    let from_a = choose::select(g, you, item.object, Purpose::Choose, from_a, select::cards(select::up_to(most)))?;
    g.end_sentence();
    let from_b = choose::select(g, you, item.object, Purpose::Choose, from_b, select::cards(select::exactly(from_a.len() as u32)))?;
    g.end_sentence();
    exchange::control_of_groups(g, item.object, (a, &from_a), (b, &from_b));
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER.between(2, 2)], trade_creatures), ..oracle::CULTURAL_EXCHANGE };

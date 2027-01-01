use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "For each creature, its controller sacrifices it unless they pay X life." (CR 101.4, 118.12a, 119.4, 701.21a, the 2012-05-01
/// rulings): in turn order from the active player, each chooses which of their creatures to pay X life for, as many as their life
/// covers (CR 119.4b: 0 can always be paid); then every payment and every sacrifice happens as one event, so a creature sacrificed
/// in it sees no life lost (CR 603.10).
fn pay_or_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x;
    let creatures: Vec<(PlayerId, ObjectId)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (g.controller(id), id))
        .collect();
    let order: Vec<PlayerId> = g.state().apnap().collect();
    let mut payments: Vec<(PlayerId, u32, ObjectId)> = Vec::new();
    players::each_in_turn(g, &order, |g, player| {
        let theirs: Vec<ObjectId> = creatures.iter().filter(|&&(p, _)| p == player).map(|&(_, id)| id).collect();
        let most = if x == 0 { theirs.len() as u32 } else { g.payable_resolution_life(player) / x };
        if most == 0 || theirs.is_empty() {
            return Ok(());
        }
        let rule = select::cards(select::up_to(most)).called("creature to pay X life for");
        let chosen = choose::select(g, player, item.object, Purpose::Choose, theirs, rule)?;
        payments.extend(chosen.into_iter().map(|id| (player, x, id)));
        Ok(())
    })?;
    g.pay_life_or_sacrifice(item.object, &creatures, &payments);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], pay_or_sacrifice), ..oracle::KILLING_WAVE };

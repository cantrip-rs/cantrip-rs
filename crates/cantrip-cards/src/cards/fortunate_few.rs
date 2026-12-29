use cantrip_api::*;
use cantrip_mechanics::{choose, players, select};
use cantrip_oracle as oracle;

/// "Choose a nonland permanent you don't control, then each other player chooses a nonland permanent they don't control that hasn't been
/// chosen this way. Destroy all other nonland permanents" (CR 608.2d, 101.4, 701.8a): you choose first, then the others in turn order
/// from the active player, each knowing the choices before theirs. Nothing is targeted, a player with none to choose chooses none (CR
/// 609.3), and the rest are destroyed at once. A permanent that is a land and something else is a land.
fn each_saves_one_they_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let nonland: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    let rule = select::Selection::of(select::as_many_as_can(1), &[select::NONLAND]).called("nonland permanent");
    let in_order: Vec<PlayerId> = std::iter::once(you).chain(g.state().apnap().filter(|&p| p != you)).collect();
    let mut saved: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &in_order, |g, player| {
        let candidates: Vec<ObjectId> = nonland.iter().copied().filter(|&id| g.controller(id) != player && !saved.contains(&id)).collect();
        saved.extend(choose::select(g, player, item.object, Purpose::Keep, candidates, rule.clone())?);
        Ok(())
    })?;
    let doomed: Vec<ObjectId> = nonland.iter().copied().filter(|id| !saved.contains(id)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_saves_one_they_dont_control), ..oracle::FORTUNATE_FEW };

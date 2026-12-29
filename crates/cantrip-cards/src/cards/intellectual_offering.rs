use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "Choose an opponent. You and that player each draw three cards.
/// Choose an opponent. Untap all nonland permanents you control and all nonland permanents that player controls." (CR 608.2c-d,
/// 115.10a, 121.2c, 701.26b): each opponent is chosen as the spell resolves, neither a target, the same or another. The two draw
/// in turn order; the permanents of both untap together.
fn offering(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(first) = choose::an_opponent(g, you, item.object, "draws three cards, as you do", 0)? else { return Ok(()) };
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == you || p == first).collect();
    for player in players {
        g.draw(player, 3);
    }
    g.end_sentence();
    let Some(second) = choose::an_opponent(g, you, item.object, "untaps their nonland permanents, as you do", 0)? else { return Ok(()) };
    let mut untapping = g.permanents_of(you);
    untapping.extend(g.permanents_of(second));
    untapping.retain(|&id| !g.chars(id).is(CardType::Land));
    g.untap_together(&untapping);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], offering), ..oracle::INTELLECTUAL_OFFERING };

use cantrip_api::*;
use cantrip_mechanics::ferocious;
use cantrip_oracle as oracle;

/// "Each player who controls a creature with power 4 or greater draws a card. Then destroy all creatures." (CR 121.2c, 608.2c,
/// 701.8): each such player draws once, the active player first, all of them asked before anything is destroyed; the creatures are
/// destroyed together whether anyone drew or not.
fn shatter(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| ferocious::you_control(g, p)).collect();
    for player in players {
        g.draw(player, 1);
    }
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.destroy_all(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], shatter), ..oracle::SHATTER_THE_SKY };

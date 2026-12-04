use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{each_discards_a_card, each_player_sacrifices};
use cantrip_oracle as oracle;

/// "When this creature enters, each player sacrifices a creature or planeswalker of their choice. Each player who can't
/// discards a card." (CR 701.21a, 101.4, 701.9): in turn order from the active player each player chooses one of their
/// creatures and planeswalkers, Plaguecrafter itself among them, and the chosen permanents are sacrificed together; then
/// each player who sacrificed nothing - none to choose, or none an effect lets them be made to sacrifice (CR 101.2) - chooses
/// a card in hand, in the same order, and those are discarded together (the rulings of 2018-10-05).
fn edict_or_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = each_player_sacrifices(g, item.object, 1, |q, id| {
        let chars = q.chars(id);
        chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
    })?;
    let cant: Vec<PlayerId> = g.state().apnap().filter(|&p| !sacrificed.iter().any(|&(who, _)| who == p)).collect();
    each_discards_a_card(g, &cant, item.object)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        edict_or_discard,
        "When this creature enters, each player sacrifices a creature or planeswalker of their choice. Each player who can't discards a card.",
    )],
    ..oracle::PLAGUECRAFTER
};

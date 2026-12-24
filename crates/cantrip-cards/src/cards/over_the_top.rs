use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library};
use cantrip_oracle as oracle;

/// "Each player reveals a number of cards from the top of their library equal to the number of nonland permanents they
/// control, puts all permanent cards they revealed this way onto the battlefield, and puts the rest into their graveyard"
/// (CR 701.20a, 110.4a): the players act together (CR 101.4). Every count is made before any card moves, the permanent cards of all
/// the players enter at once, each under its owner's control, and then the rest go to the graveyards at once.
fn each_player_reveals_and_puts_permanents_onto_the_battlefield(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut entering: Vec<(ObjectId, PlayerId)> = Vec::new();
    let mut rest: Vec<ObjectId> = Vec::new();
    for player in players {
        let nonland = g.permanents_of(player).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).count();
        let revealed = top_of_library(g, player, nonland);
        if revealed.is_empty() {
            continue;
        }
        g.reveal(player, &revealed);
        for card in revealed {
            if targets::is_permanent_card(&g.chars(card)) {
                entering.push((card, player));
            } else {
                rest.push(card);
            }
        }
    }
    g.put_all_onto_battlefield(&entering)?;
    g.put_into_graveyard(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_reveals_and_puts_permanents_onto_the_battlefield),
    ..oracle::OVER_THE_TOP
};

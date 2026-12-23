use cantrip_api::*;
use cantrip_mechanics::{choose, players, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

const DISCARD_AND_DRAW: u8 = 0;
const TAKE_DAMAGE: u8 = 1;

/// "Each opponent faces a villainous choice - That opponent discards all the cards in their hand, then draws that many cards minus one,
/// or this creature deals damage to that player equal to the number of cards in their hand" (CR 701.55): each opponent in turn order
/// chooses, either option even if it is impossible, and what they chose is done before the next one chooses (CR 701.55d). "That many" is
/// the cards actually discarded; one less than none is none (CR 107.1b).
fn each_opponent_faces_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.ability.card;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    for opponent in opponents {
        if !players::reached(g, opponent) {
            continue;
        }
        let choice = choose::one_of(g, opponent, item.object, vec![Label::Card(card, DISCARD_AND_DRAW), Label::Card(card, TAKE_DAMAGE)])?;
        let hand = g.state().zone(Zone::hand(opponent)).to_vec();
        if choice == DISCARD_AND_DRAW {
            let discarded = g.discard_together(&hand).len() as u32;
            g.end_sentence();
            g.draw(opponent, discarded.saturating_sub(1));
        } else {
            g.damage(item.object, Target::Player(opponent), hand.len() as u32);
        }
        g.end_sentence();
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_opponent_faces_the_choice,
        "Sanctified Rules of Combat \u{2014} When this creature enters, each opponent faces a villainous choice \u{2014} That opponent discards all the cards in their hand, then draws that many cards minus one, or this creature deals damage to that player equal to the number of cards in their hand.",
    )],
    labels: &["Discard your hand, then draw that many cards minus one", "Take damage equal to the number of cards in your hand"],
    ..oracle::SYCORAX_COMMANDER
};

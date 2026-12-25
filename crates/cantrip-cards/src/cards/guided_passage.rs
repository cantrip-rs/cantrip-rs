use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

fn neither_creature_nor_land(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| !q.chars(card).is(CardType::Creature) && !q.chars(card).is(CardType::Land))
}

const ONE: select::Count = select::as_many_as_can(1);

/// The three cards the opponent chooses, in the order printed (CR 205.2a). A kind the library has none of is passed over (the ruling).
const KINDS: [select::Selection; 3] = [
    select::creature_cards(ONE),
    select::land_cards(ONE),
    select::Selection::of(ONE, &[select::part(&(neither_creature_nor_land as SelectFn), 0, "")]).called("noncreature, nonland"),
];

/// "Reveal the cards in your library. An opponent chooses from among them a creature card, a land card, and a noncreature,
/// nonland card. You put the chosen cards into your hand. Then shuffle." (CR 701.20a, 608.2d). One opponent makes all three
/// choices; a card that is both a creature and a land may be chosen as either or as both (CR 205.2b), and as both it is one card
/// for the hand. The cards go to the hand together, still revealed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let library: Vec<ObjectId> = g.state().library_cards(you).collect();
    g.reveal(you, &library);
    let mut chosen = Vec::new();
    if let Some(chooser) = choose::an_opponent_to_choose(g, you, item.object)? {
        for kind in KINDS {
            let picked = choose::select(g, chooser, item.object, Purpose::PutIntoHand, library.clone(), kind)?;
            for card in picked {
                if !chosen.contains(&card) {
                    chosen.push(card);
                }
            }
        }
    }
    g.return_to_hand_revealed(&chosen);
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::GUIDED_PASSAGE
};

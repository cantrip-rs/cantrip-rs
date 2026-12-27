use cantrip_api::*;
use cantrip_mechanics::{players, targets::filters};
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Another creature or an artifact" (CR 701.21a): "another" is said of the creature alone, so a Sivriss that is an artifact may
/// be sacrificed to its own ability.
fn another_creature_or_an_artifact(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    filters::another_creature(q, asker, id) || q.chars(id).is(CardType::Artifact)
}

static PAY_QUESTION: Question = Question::new(
    "Pay",
    "pay {cost}, or let {subject} return to its owner's hand?",
    "",
    "Pay {cost}",
    "Return {subject}",
);

/// "For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 3 life":
/// the whole of it for one opponent, in turn order, before the next one's card is milled (ruling 2022-06-10; CR 118.12a). A card
/// that is not in the graveyard, a replacement effect having sent it elsewhere, can't be returned, and nobody is asked to pay for it.
fn mill_and_return_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    for player in opponents {
        if !players::reached(g, player) {
            continue;
        }
        let mut milled = g.mill(you, 1);
        milled.retain(|&card| g.obj(card).zone == Zone::graveyard(you));
        let Some(&card) = milled.first() else { continue };
        if !g.may_pay(g.item_asker(item, player), card, Cost::pay_life(3), &PAY_QUESTION)? {
            g.return_to_hand(&milled);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(sacrifice(1, another_creature_or_an_artifact)),
        mill_and_return_for_each_opponent,
        "{T}, Sacrifice another creature or an artifact: For each opponent, you mill a card, then return that card from your graveyard to your hand unless that player pays 3 life.",
    )],
    ..oracle::SIVRISS_NIGHTMARE_SPEAKER
};

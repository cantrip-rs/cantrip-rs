use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

const PUT_ONTO_BATTLEFIELD: Question = Question::new(
    "PutExiledCreatureOntoBattlefield",
    "put the exiled card onto the battlefield?",
    "If you don't, it goes to its owner's hand",
    "Put it onto the battlefield",
    "Don't",
)
.no_default();

/// "I — Search your library for a card, exile it face down, then shuffle." (CR 701.23, 406.3): the card is exiled with this
/// Saga, and the searcher, who looked at it, may go on looking.
fn search_and_exile_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let found = library::search(g, you, you, item.object, SearchDestination::ExileFaceDown, select::CARD)?;
    let exiled = g.exile_face_down(&found, Some(g.linked(item)));
    g.look_at(you, &exiled);
    g.shuffle(you);
    Ok(())
}

/// "II — Turn the exiled card face up. If it's a creature card, you lose life equal to its mana value." (CR 607.2a): every
/// card this Saga exiled; with a creature card among them, the loss is their combined mana value (the ruling).
fn turn_face_up_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    g.turn_exiled_face_up(&cards);
    g.end_sentence();
    if cards.iter().any(|&card| g.chars(card).is(CardType::Creature)) {
        let total: u32 = cards.iter().map(|&card| g.mana_value(card)).sum();
        g.lose_life(item.controller, total as i32);
    }
    Ok(())
}

/// "III — You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the
/// battlefield, put it into its owner's hand." (CR 607.2a, 110.4a, 400.3): with a creature card among the exiled cards, you
/// may put all the permanent cards onto the battlefield or none; every card left goes to its owner's hand (the ruling).
fn put_onto_battlefield_or_into_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = g.exiled_with(g.linked(item));
    let mut entering: Vec<(ObjectId, PlayerId)> = Vec::new();
    if cards.iter().any(|&card| g.chars(card).is(CardType::Creature)) && effects::ask_may(g, you, item.object, Purpose::Ask(&PUT_ONTO_BATTLEFIELD))? {
        entering = cards.iter().filter(|&&card| targets::is_permanent_card(&g.chars(card))).map(|&card| (card, you)).collect();
    }
    if !entering.is_empty() {
        g.put_all_onto_battlefield(&entering)?;
    }
    let rest = library::still_exiled(g, &cards);
    g.return_to_hand(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, search_and_exile_face_down, "I \u{2014} Search your library for a card, exile it face down, then shuffle."),
        chapter(2, turn_face_up_and_lose_life, "II \u{2014} Turn the exiled card face up. If it's a creature card, you lose life equal to its mana value."),
        chapter(3, put_onto_battlefield_or_into_hand, "III \u{2014} You may put the exiled card onto the battlefield if it's a creature card. If you don't put it onto the battlefield, put it into its owner's hand."),
    ],
    ..oracle::THE_CREATION_OF_AVACYN
};

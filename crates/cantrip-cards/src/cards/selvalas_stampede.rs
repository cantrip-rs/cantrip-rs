use cantrip_api::*;
use cantrip_mechanics::{hand, library, select, vote};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal a creature card for each wild vote. Put those creature cards onto
/// the battlefield, then shuffle the rest into your library. You may put a permanent card from your hand onto the battlefield
/// for each free vote." The creatures enter together, then the cards from the hand together (the ruling). The library is
/// shuffled even with no card revealed (CR 701.24d).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let [wild, free] = vote::for_options::<2>(g, item, &CARD)?;
    let (creatures, _) = library::reveal_until_n(g, you, wild.len(), &|q, card| q.chars(card).is(CardType::Creature));
    let entering: Vec<(ObjectId, PlayerId)> = creatures.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    g.shuffle(you);
    if !free.is_empty() {
        let rule = select::Selection::of(select::up_to(count_u32(free.len())), &[select::PERMANENT_CARD]).called("permanent");
        hand::may_put_up_to_onto_battlefield(g, you, item.object, rule)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["wild", "free"], ..oracle::SELVALAS_STAMPEDE };

use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, choose, effects, players, select};
use cantrip_oracle as oracle;

/// "Each player chooses a nonland permanent they control. Return all nonland permanents not chosen this way to their owners'
/// hands. Then you draw a card for each opponent who has more cards in their hand than you." (CR 101.4, 400.3, 121.1): the
/// players choose in turn order, each knowing the choices before (the ruling); the others leave together; the hands are
/// compared after that, before any card is drawn, a token returned to one being no card in it (CR 108.2b).
fn consuming_tide(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::of(select::exactly(1), &[select::NONLAND]).called("nonland permanent");
    let all: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    let mut theirs: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &all, |g, who| {
        let nonland: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
        chosen.extend(choose::select(g, who, item.object, Purpose::Keep, nonland.clone(), rule.clone())?);
        theirs.extend(nonland);
        Ok(())
    })?;
    theirs.retain(|id| !chosen.contains(id));
    g.return_to_hand(&theirs);
    g.end_sentence();
    let yours = cards_in_hand(g, item.controller);
    let more = g.state().opponents(item.controller).filter(|&opponent| cards_in_hand(g, opponent) > yours).count() as u32;
    effects::draw(g, item, more)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], consuming_tide), ..oracle::CONSUMING_TIDE };

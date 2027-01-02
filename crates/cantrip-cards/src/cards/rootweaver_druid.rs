use cantrip_api::*;
use cantrip_mechanics::{choose, library, players, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for up to three basic land cards?",
    "Put one onto the battlefield tapped under your opponent's control and the rest under yours, then shuffle",
    "Search",
    "Don't search",
);

/// Which of the lands an opponent found goes to you: the choice says so, as the card chosen is the one they give up.
const FOR_YOU: Selection = select::cards(select::exactly(1)).called("basic land card to put onto the battlefield under your opponent's control");

/// "Each opponent may search their library for up to three basic land cards. They each put one of those cards onto the
/// battlefield tapped under your control and the rest onto the battlefield tapped under their control. Then each player who
/// searched their library this way shuffles." (CR 101.4, 608.2c, 701.23, 701.24): each opponent in turn order from the active
/// player decides, searches and puts the lands onto the battlefield before the next does, knowing what those before did, and
/// chooses which one goes to you; the shuffles come after all of them (the rulings).
fn each_opponent_searches_and_shares(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    let mut searched = Vec::new();
    players::each_in_turn(g, &opponents, |g, player| {
        if !library::ask_may_search(g, player, item.object, &ASK)? {
            return Ok(());
        }
        let rule = select::basic_land_cards(select::up_to(3));
        let found = library::search(g, player, player, item.object, SearchDestination::BattlefieldTapped, rule)?;
        searched.push(player);
        let yours = match found[..] {
            [] => return Ok(()),
            [only] => only,
            _ => match choose::select(g, player, item.object, Purpose::Choose, found.clone(), FOR_YOU)?.first() {
                Some(&chosen) => chosen,
                None => return Ok(()),
            },
        };
        let rows: Vec<(ObjectId, PlayerId, bool)> = found.iter().map(|&land| (land, if land == yours { you } else { player }, true)).collect();
        g.put_all_onto_battlefield_as(&rows)?;
        g.end_sentence();
        Ok(())
    })?;
    for player in searched {
        g.shuffle(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        each_opponent_searches_and_shares,
        "When this creature enters, each opponent may search their library for up to three basic land cards. They each put one of those cards onto the battlefield tapped under your control and the rest onto the battlefield tapped under their control. Then each player who searched their library this way shuffles.",
    )],
    ..oracle::ROOTWEAVER_DRUID
};

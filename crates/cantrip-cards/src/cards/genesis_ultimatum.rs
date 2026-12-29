use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top five cards of your library. Put any number of permanent cards from among them onto the battlefield and the rest
/// into your hand. Exile Genesis Ultimatum." (CR 110.2a, 303.4f, 608.2c-d, 608.2n): the chosen cards enter together; what didn't
/// enter, one that couldn't included, goes to hand unrevealed. The spell is exiled by its own last instruction, whatever was put
/// (the rulings).
fn ultimatum(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 5);
    if !looked.is_empty() {
        g.look_at(you, &looked);
        let rule = select::cards(select::ANY_NUMBER).with(select::PERMANENT_CARD).called("permanent");
        let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
        if !chosen.is_empty() {
            let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
            g.put_all_onto_battlefield(&entering)?;
        }
        let rest: Vec<ObjectId> = looked.into_iter().filter(|&c| g.obj(c).became.is_none() && g.obj(c).zone == Zone::library(you)).collect();
        g.return_to_hand(&rest);
    }
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], ultimatum), ..oracle::GENESIS_ULTIMATUM };

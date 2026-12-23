use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::library::ask_library_order;
use cantrip_mechanics::{choose, select, targets, top_of_library, triggers};
use cantrip_oracle as oracle;

const LOOK: Question = Question::new(
    "LookAtTopXOfYourLibrary",
    "look at the top cards of your library?",
    "X is that creature's power. If you do, put one of those cards on top and the rest on the bottom in any order",
    "Look",
    "Don't look",
);

/// "Whenever a creature you control enters, you may look at the top X cards of your library, where X is that creature's power. If
/// you do, put one of those cards on top of your library and the rest on the bottom of your library in any order." (CR 401.4,
/// 608.2h): X is the entering creature's power as the ability resolves, or the power it last had once it has left (CR 113.7a); a
/// power of zero or less looks at nothing, and a shorter library shows what it has (CR 609.3).
fn look_at_the_top_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let you = item.controller;
    let x = targets::power_or_last_known(g, creature).max(0) as usize;
    if x == 0 || !ask_may(g, you, item.object, Purpose::Ask(&LOOK))? {
        return Ok(());
    }
    let looked = top_of_library(g, you, x);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let top = choose::select(g, you, item.object, Purpose::PutOnTop, looked.clone(), select::cards(select::exactly(1)))?;
    let rest: Vec<ObjectId> = looked.iter().copied().filter(|card| !top.contains(card)).collect();
    let rest = ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &top, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ENTERS,
        look_at_the_top_cards,
        "Whenever a creature you control enters, you may look at the top X cards of your library, where X is that creature's power. If you do, put one of those cards on top of your library and the rest on the bottom of your library in any order.",
    )],
    ..oracle::CREAM_OF_THE_CROP
};

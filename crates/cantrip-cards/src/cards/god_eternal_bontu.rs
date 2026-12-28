use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice any number of other permanents, then draw that many cards." (CR 701.21a, 608.2c): chosen as the ability resolves,
/// none included, sacrificed together; "that many" is how many were sacrificed, and what triggers on them waits until after
/// the draw (the ruling).
fn sacrifice_others_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let others: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&p| p != item.object).collect();
    let rule = select::cards(select::ANY_NUMBER).called("other permanent");
    let chosen = choose::select(g, you, item.object, Purpose::Sacrifice, others, rule)?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    g.draw(you, sacrificed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, sacrifice_others_then_draw, "When God-Eternal Bontu enters, sacrifice any number of other permanents, then draw that many cards."),
        triggered(
            triggers::THIS_DIES_OR_IS_EXILED,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(2)).map(drop),
            "When God-Eternal Bontu dies or is put into exile from the battlefield, you may put her into her owner's library third from the top.",
        ),
    ],
    ..oracle::GOD_ETERNAL_BONTU
};

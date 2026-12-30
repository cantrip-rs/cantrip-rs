use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "You may sacrifice a creature. If you do, look at the top X cards of your library, where X is that creature's mana value.
/// You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random
/// order" (CR 118.12, 608.2h): X is the mana value the creature had as it last was on the battlefield; X of 0 looks at none.
fn advance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = effects::may_sacrifice(g, you, item.object, select::creature_cards(select::up_to(1)))?;
    let Some(&creature) = sacrificed.permanents().first() else { return Ok(()) };
    let x = g.mana_value(creature);
    g.end_sentence();
    let looked = top_of_library(g, you, x as usize);
    g.look_at(you, &looked);
    let rule = select::creature_cards(select::up_to(1));
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, looked.clone(), rule)?.first() {
        g.put_all_onto_battlefield(&[(card, you)])?;
    }
    g.end_sentence();
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        advance,
        "At the beginning of your end step, you may sacrifice a creature. If you do, look at the top X cards of your library, where X is that creature's mana value. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::INDUSTRIAL_ADVANCEMENT
};

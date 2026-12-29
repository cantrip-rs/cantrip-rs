use cantrip_api::*;
use cantrip_mechanics::{choose, history, library, select, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library, where X is the total amount of life your opponents lost this turn. Exile one of those cards
/// and put the rest on the bottom of your library in a random order. You may play the exiled card this turn." (CR 119.3, 401.4, 305.1):
/// the life lost is counted as this resolves, whatever was gained since, and by an opponent who has left the game too (the rulings).
/// With no life lost or an empty library there is no card to look at. The exile is not a choice to decline; only a card that did
/// reach exile may be played.
fn look_at_top_x_exile_one_to_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let lost: u32 = history::life_lost_by_opponents_this_turn(g.state(), g.history(), you);
    let looked = top_of_library(g, you, lost as usize);
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::Exile, looked.clone(), select::cards(select::exactly(1)))?;
    for card in chosen {
        let exiled = g.exile(card);
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.allow_play(exiled, you, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
        }
    }
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
        look_at_top_x_exile_one_to_play,
        "At the beginning of each of your postcombat main phases, look at the top X cards of your library, where X is the total amount of life your opponents lost this turn. Exile one of those cards and put the rest on the bottom of your library in a random order. You may play the exiled card this turn.",
    )],
    ..oracle::FLORIAN_VOLDAREN_SCION
};

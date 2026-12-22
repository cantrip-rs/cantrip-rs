use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_BLOCKS;
use cantrip_mechanics::{delayed, history, lands, library};
use cantrip_oracle as oracle;

/// "At end of combat, destroy it and all creatures it blocked this turn" (CR 603.7c, 701.8a, 509.1h): the Vanguard, if it is
/// still the permanent that blocked (CR 400.7), and every creature this turn's blocks made it block, asked of the history so
/// one removed from combat still counts, and so does each of them after the Vanguard has left. All are destroyed at once.
fn destroy_it_and_all_it_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    let mut doomed = history::creatures_blocked_by_this_turn(g, it);
    if g.state().battlefield().contains(&it) {
        doomed.push(it);
    }
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_BLOCKS,
            delayed::at_end_of_combat_about_this,
            "When this creature blocks, at end of combat, destroy it and all creatures it blocked this turn.",
        ),
        ability(
            cost("{5}, {T}"),
            library::search_for_a_subtype_permanent_to_battlefield::<{ lands::sub(Subtype::Rebel) }, 4>,
            "{5}, {T}: Search your library for a Rebel permanent card with mana value 4 or less, put it onto the battlefield, then shuffle.",
        ),
    ],
    delayed: &[delayed_trigger(destroy_it_and_all_it_blocked, "At end of combat, destroy it and all creatures it blocked this turn.")],
    ..oracle::DEFIANT_VANGUARD
};

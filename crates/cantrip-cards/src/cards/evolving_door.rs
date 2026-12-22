use cantrip_api::*;
use cantrip_mechanics::{library, play_during_resolution, select, targets};
use cantrip_oracle as oracle;

/// Each card chosen has exactly `n` colors (CR 105.2).
fn has_exactly_n_colors(q: &dyn Query, choice: &Choice, n: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.iter().count() as u32 == n)
}

/// "Count the colors of the sacrificed creature, then search your library for a creature card that's exactly that many colors
/// plus one. Exile that card, then shuffle. You may cast the exiled card" (CR 701.23): the creature is read as it last was on
/// the battlefield (CR 608.2h). The search may find nothing (CR 701.23b), as it must for a creature of all five colors. The
/// card is cast as the ability resolves, for its costs, or stays exiled (CR 608.2g, and the ruling).
fn search_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let you = item.controller;
    let colors = g.chars(sacrificed).colors.iter().count() as u32 + 1;
    let rule = select::creature_cards(select::up_to(1))
        .with(select::part(&(has_exactly_n_colors as SelectFn), colors, "with exactly {n} colors"))
        .called("creature card with one more color");
    let found = library::search(g, you, you, item.object, SearchDestination::Exile, rule)?;
    let exiled = g.exile_all(&found);
    g.shuffle(you);
    g.end_sentence();
    if let Some(&card) = exiled.first() {
        play_during_resolution::may_play(g, you, card, CastTerms::default(), false, Purpose::Cast)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP).and(sacrifice(1, targets::filters::creature)),
        search_and_cast,
        "{1}, {T}, Sacrifice a creature: Count the colors of the sacrificed creature, then search your library for a creature card that's exactly that many colors plus one. Exile that card, then shuffle. You may cast the exiled card. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::EVOLVING_DOOR
};

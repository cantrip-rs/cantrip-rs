use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, put a page counter on this artifact" (CR 603.2, 122.1).
fn page(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Page, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            page,
            "Whenever you cast an instant or sorcery spell, put a page counter on this artifact.",
        ),
        ability(
            cost("{5}, {T}"),
            |g, item| effects::draw(g, item, 1),
            "{5}, {T}: Draw a card. This ability costs {1} less to activate for each page counter on this artifact.",
        )
        .cost_change(cost_reduction::ability_cheaper_per_counter_on_this::<{ CounterKind::Page as usize }>),
    ],
    ..oracle::DIARY_OF_DREAMS
};

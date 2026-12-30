use cantrip_api::*;
use cantrip_mechanics::{counters, effects, library::{self, Rest}, triggers};
use cantrip_oracle as oracle;

/// "Remove all eyeball counters from this artifact" as a cost (CR 118.3, 122.1): every one there is; with none on it the cost removes none,
/// and is paid.
static REMOVE_ALL_EYEBALL_COUNTERS: cantrip_api::pay::PayRule =
    counters::remove_all_from_this::<{ CounterKind::Eyeball as usize }>(|_, _| "Remove all eyeball counters".into());

/// "Look at the top X cards of your library, where X is the number of eyeball counters removed this way. Put one of them into your hand and
/// the rest on the bottom of your library in any order." (CR 401.4): the counters there were as the ability was activated, all of which its
/// cost removed.
fn look_at_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, item.counted as usize, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_DIES,
            effects::counters_on_self::<{ CounterKind::Eyeball as usize }, 2>,
            "Whenever a creature you control dies, put two eyeball counters on this artifact.",
        ),
        ability(
            cost("{3}, {T}").and(part(&REMOVE_ALL_EYEBALL_COUNTERS, 1)),
            look_at_that_many,
            "{3}, {T}, Remove all eyeball counters from this artifact: Look at the top X cards of your library, where X is the number of eyeball counters removed this way. Put one of them into your hand and the rest on the bottom of your library in any order.",
        )
        .counted_by(counters::on_this::<{ CounterKind::Eyeball as usize }>),
    ],
    ..oracle::JAR_OF_EYEBALLS
};

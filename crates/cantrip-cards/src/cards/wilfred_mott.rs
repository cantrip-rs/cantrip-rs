use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "Look to the Stars: At the beginning of your upkeep, put a time counter on Wilfred Mott. Then look at the top X cards of your
/// library, where X is the number of time counters on Wilfred Mott. You may put a nonland permanent card with mana value 3 or
/// less from among them onto the battlefield. Put the rest on the bottom of your library in a random order." (CR 603.2, 122.1,
/// 608.2c, 701.24). The counter goes on first, so X is at least one while Wilfred is there, and only time counters are
/// counted, as they were last on Wilfred if it has left (the ruling); each card is judged alone for "mana value 3 or less"
/// (CR 202.3e), and a permanent card that is a land is not a nonland permanent card, so it is not chosen.
fn look_to_the_stars(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Time, 1);
    let x = g.obj(item.object).counters(CounterKind::Time).max(0) as usize;
    let rule = select::Selection::new(select::up_to(1))
        .with(select::NONLAND)
        .with(select::PERMANENT_CARD)
        .with(select::mana_value_at_most(3))
        .called("nonland permanent");
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, x, rule, false, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            look_to_the_stars,
            "Look to the Stars — At the beginning of your upkeep, put a time counter on Wilfred Mott. Then look at the top X cards of your library, where X is the number of time counters on Wilfred Mott. You may put a nonland permanent card with mana value 3 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::WILFRED_MOTT
};

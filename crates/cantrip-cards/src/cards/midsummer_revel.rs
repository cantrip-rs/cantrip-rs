use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create X 3/3 green Beast creature tokens, where X is the number of verse counters on this enchantment" (CR 111.1, 608.2h): the
/// counters it had as it last existed.
fn make_beasts(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let verses = g.obj(item.object).counters(CounterKind::Verse) as u32;
    tokens::create(g, item.controller, &tokens::BEAST_3_3, verses)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Verse as usize }>,
            "At the beginning of your upkeep, you may put a verse counter on this enchantment.",
        ),
        ability(
            cost("{G}").and(SACRIFICE_THIS),
            make_beasts,
            "{G}, Sacrifice this enchantment: Create X 3/3 green Beast creature tokens, where X is the number of verse counters on this enchantment.",
        ),
    ],
    ..oracle::MIDSUMMER_REVEL
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];

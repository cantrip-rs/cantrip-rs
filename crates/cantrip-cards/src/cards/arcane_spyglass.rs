use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card and put a charge counter on this artifact." (CR 121.1, 122.1)
fn draw_and_charge(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.add_counters(item.object, CounterKind::Charge, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}, {T}").and(sacrifice(1, targets::filters::land)), draw_and_charge, "{2}, {T}, Sacrifice a land: Draw a card and put a charge counter on this artifact."),
        ability(remove_counters(CounterKind::Charge, 3), |g, item| effects::draw(g, item, 1), "Remove three charge counters from this artifact: Draw a card."),
    ],
    ..oracle::ARCANE_SPYGLASS
};

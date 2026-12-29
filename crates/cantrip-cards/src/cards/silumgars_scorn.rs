use cantrip_api::*;
use cantrip_mechanics::{behold, history, lands, reveal_cost, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}. If you revealed a Dragon card or controlled a Dragon as you cast this
/// spell, counter that spell instead." (CR 601.2i, 701.6a, 118.12a): the card revealed is the optional additional cost, paid,
/// which a copy has too (CR 707.10); the Dragon controlled is the cast's own fact, which only its caster has, so a copy has
/// none (the rulings). Neither is asked again as this resolves.
fn scorn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = reveal_cost::revealed(g, &g.item_asker(item, item.controller));
    let controlled = history::you_cast_it_and_the_fact_held(g, item.object, item.controller);
    if revealed || controlled {
        cantrip_mechanics::counter_target(g, item, 0);
    } else {
        cantrip_mechanics::counter_unless_pays(g, item, 0, generic(1))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], scorn),
    cast_fact: Some(history::controlled_a_as_cast::<{ lands::sub(Subtype::Dragon) }>),
    optional_cost: Some(OptionalCost::new(reveal_cost::reveal_a_card(behold::dragon, "Dragon card"))),
    labels: &["Cast without revealing", "Reveal a Dragon card from your hand"],
    ..oracle::SILUMGARS_SCORN
};

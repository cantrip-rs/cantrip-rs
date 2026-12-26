use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, tokens};
use cantrip_oracle as oracle;

/// "+1: Create two 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step." The delayed
/// ability is about those tokens (CR 603.7c), whoever controls them by then.
fn two_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = tokens::create(g, item.controller, &tokens::ELEMENTAL_3_1_RED_HASTE, 2)?;
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

fn x_to_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, u32::from(item.x));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), two_elementals, "+1: Create two 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step."),
        ability(loyalty(0), effects::discard_hand_then_draw_that_many::<1>, "0: Discard all the cards in your hand, then draw that many cards plus one."),
        ability(loyalty_minus_x(), x_to_each_creature, "\u{2212}X: Chandra deals X damage to each creature."),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::CHANDRA_FLAMECALLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_3_1_RED_HASTE];

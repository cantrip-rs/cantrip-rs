use cantrip_api::pay::{chosen, PayPart, PayParts, PayRule, Payment};
use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Exile a creature card from your graveyard" as the optional additional cost of this spell (CR 118.8, 601.2b): the card is exiled
/// with the spell, and so with the permanent it becomes (CR 607.2q). `EXILE_FROM_GRAVEYARD` links the cards only to an ability's cost
/// (`Payment::linked`), so this rule takes its exile through `exile_link`, as behold does.
static EXILE_A_CREATURE_CARD: PayRule = PayRule { pay: exile_linked_to_the_spell, ..chosen::EXILE_FROM_GRAVEYARD };

fn exile_linked_to_the_spell(g: &mut dyn Game, p: &Payment, picked: &[ObjectId]) -> Result<Option<Vec<ObjectId>>, Suspend> {
    let exiled = match p.exile_link(g) {
        Some(by) => g.exile_with(picked, by, false),
        None => g.exile_all(picked),
    };
    Ok(Some(exiled))
}

/// "It gets +X/+X until end of turn, where X is the power of the exiled card" (CR 611.2a, 608.2h): X is read as the trigger resolves,
/// from the card exiled with this creature, its power as the card has it in exile; a negative power gives zero (CR 107.1b). The pump
/// is on this creature.
fn plus_x_for_the_exiled_cards_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&card) = g.exiled_with(g.linked(item)).first() else { return Ok(()) };
    let x = g.chars(card).power.unwrap_or(0).max(0);
    cantrip_mechanics::pump(g, item.object, item.object, x, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // As an additional cost to cast this spell, you may exile a creature card from your graveyard (CR 601.2b).
    optional_cost: Some(OptionalCost::new(Cost { parts: PayParts::of(PayPart { filter: Some(targets::filters::creature),..PayPart::new(&EXILE_A_CREATURE_CARD, 1) }), ..Cost::NONE })),
    labels: &["Cast without exiling a creature card", "Exile a creature card from your graveyard"],
    abilities: &[triggered(triggers::THIS_ATTACKS, plus_x_for_the_exiled_cards_power, "Whenever this creature attacks, if a card is exiled with it, it gets +X/+X until end of turn, where X is the power of the exiled card.")
        .condition(triggers::a_card_is_exiled_with_this)],
    ..oracle::REDEMPTOR_DREADNOUGHT
};

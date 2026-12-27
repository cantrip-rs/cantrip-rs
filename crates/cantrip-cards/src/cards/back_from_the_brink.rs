use cantrip_api::pay::{chosen, PayParts, PayRule};
use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Exile a creature card from your graveyard and pay its mana cost" (CR 118.1, 202.1, 602.2b): the card is chosen as the ability is
/// activated, and its mana cost is mana the activation costs. A double-faced card's is its front face's (CR 712.6a), and an {X} in it
/// is 0, the card being no spell.
static EXILE_AND_PAY: PayRule = PayRule {
    more_mana: Some(|q, _, exiled| exiled.iter().fold(ManaCost::ZERO, |sum, &id| sum.plus(&q.mana_cost(id)))),
    words: |_, _| String::from("Exile a creature card from your graveyard and pay its mana cost"),
    ..chosen::EXILE_FROM_GRAVEYARD
};

/// A creature card that has a mana cost: one with none has an unpayable cost (CR 118.6).
fn creature_card_with_a_mana_cost(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && q.card(chars.card).has_cost
}

/// "Create a token that's a copy of that card" (CR 707.2): the card the cost exiled.
fn copy_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = g.history().ability_cost_objects(item.serial, CostPart(0)).next() else { return Ok(()) };
    let values = g.copiable_values(card);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost { parts: PayParts::one_filtered(&EXILE_AND_PAY, 1, creature_card_with_a_mana_cost), ..Cost::NONE },
        copy_the_exiled_card,
        "Exile a creature card from your graveyard and pay its mana cost: Create a token that's a copy of that card. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::BACK_FROM_THE_BRINK
};

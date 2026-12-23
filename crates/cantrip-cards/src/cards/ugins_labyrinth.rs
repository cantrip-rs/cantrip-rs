use cantrip_api::select::{part, Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

/// "Colorless" (CR 105.2c): a card with no color.
fn colorless(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).colors.is_empty())
}

/// "Imprint \u{2014} When this land enters, you may exile a colorless card with mana value 7 or greater from your hand" (CR 607.2a):
/// up to one card, exiled with this land. Declining exiles nothing.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::new(select::up_to(1))
        .with(select::mana_value_at_least(7))
        .with(part(&(colorless as SelectFn), 0, "colorless"))
        .called("colorless card with mana value 7 or greater");
    hand::exile_from_your_hand_with(g, item, rule)?;
    Ok(())
}

/// "{T}: Add {C}. If a card is exiled with this land, add {C}{C} instead" (CR 605.1a, 607.2a): two colorless when the card
/// imprinted on this land is still in exile, one otherwise.
fn add_colorless_twice_if_a_card_is_exiled(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let q: &dyn Query = g;
    let amount = if triggers::a_card_is_exiled_with_this(q, asker) { 2 } else { 1 };
    g.add_mana(asker.controller, Mana::C, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, imprint, "Imprint \u{2014} When this land enters, you may exile a colorless card with mana value 7 or greater from your hand."),
        mana_ability(TAP, add_by(add_colorless_twice_if_a_card_is_exiled), "{T}: Add {C}. If a card is exiled with this land, add {C}{C} instead."),
        ability(TAP, effects::return_exiled_to_hand, "{T}: Return the exiled card to its owner's hand."),
    ],
    ..oracle::UGINS_LABYRINTH
};

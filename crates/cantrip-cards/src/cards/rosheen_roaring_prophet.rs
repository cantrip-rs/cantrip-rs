use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// "A card with {X} in its mana cost" (CR 107.3, 202.1): read from the printed cost, whatever {X} is worth where the card is.
fn x_in_its_mana_cost(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.mana_cost(card).x > 0)
}

/// Cards with {X} in their mana cost.
const X_CARD: Part = select::part(&(x_in_its_mana_cost as SelectFn), 0, "with {X} in its mana cost");

/// "When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among them into your hand" (CR 701.17a,
/// 608.2d).
fn mill_six_then_may_take_a_card_with_x_in_its_cost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_select_to_hand(g, item, 6, Selection::of(select::up_to(1), &[X_CARD]))
}

/// "Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each card revealed this way" (CR 605.3b,
/// 701.20a): chosen as the mana ability resolves, none included. The whole hand is handed to the question, so it is asked whatever
/// the hand holds (CR 400.2). "Spend this mana only on costs that contain {X}" is the ability's, not this function's.
fn reveal_x_cards_in_hand_and_add_two_colorless_each(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let you = asker.controller;
    let hand = g.hand_of(you).to_vec();
    let revealed = choose::select(g, you, asker.source, Purpose::Reveal, hand, Selection::of(select::ANY_NUMBER, &[X_CARD]))?;
    if !revealed.is_empty() {
        g.reveal(you, &revealed);
        g.end_sentence();
        g.add_mana(you, Mana::C, 2 * revealed.len() as u32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, mill_six_then_may_take_a_card_with_x_in_its_cost, "When Rosheen enters, mill six cards. You may put a card with {X} in its mana cost from among them into your hand."),
        mana_ability(
            TAP,
            add_by(reveal_x_cards_in_hand_and_add_two_colorless_each).only_for(ManaRestriction::XCosts),
            "{T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each card revealed this way. Spend this mana only on costs that contain {X}.",
        ),
    ],
    ..oracle::ROSHEEN_ROARING_PROPHET
};

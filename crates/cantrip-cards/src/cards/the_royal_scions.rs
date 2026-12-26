use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, history, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 and gains first strike and trample until end of turn" (CR 611.2a): one effect.
fn pump_first_strike_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::Pump(2, 0), Duration::EndOfTurn);
        let gained = Keywords::of(&[Keyword::FirstStrike, Keyword::Trample]);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(gained), Duration::EndOfTurn);
    });
    Ok(())
}

/// "Draw four cards. When you do, ..." (CR 603.12): the reflexive ability triggers once if you drew at least four cards this way, those a
/// replacement effect made you draw among them, and not if you drew fewer (the 2019 rulings).
fn draw_four_and_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = history::drawn_this_turn(g, item.controller);
    g.draw(item.controller, 4);
    if history::drawn_this_turn(g, item.controller) >= before + 4 {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(g.card_id(&CARD), 0), Target::None);
    }
    Ok(())
}

/// "The Royal Scions deals damage to any target equal to the number of cards in your hand" (CR 608.2h), counted as this resolves.
fn damage_for_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as u32;
    cantrip_mechanics::damage_target(g, item, 0, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::loot, "+1: Draw a card, then discard a card."),
        ability(
            loyalty(1),
            pump_first_strike_and_trample,
            "+1: Target creature gets +2/+0 and gains first strike and trample until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            loyalty(-8),
            draw_four_and_when_you_do,
            "\u{2212}8: Draw four cards. When you do, The Royal Scions deals damage to any target equal to the number of cards in your hand.",
        ),
    ],
    delayed: &[delayed_trigger(
        damage_for_cards_in_hand,
        "When you do, The Royal Scions deals damage to any target equal to the number of cards in your hand.",
    )
    .targets(&[targets::ANY])],
    ..oracle::THE_ROYAL_SCIONS
};

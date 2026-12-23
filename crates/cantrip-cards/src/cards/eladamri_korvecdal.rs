use cantrip_api::*;
use cantrip_mechanics::{another_untapped_creature_you_control, choose, select, targets::filters::creature, top_of_library, your_turn};
use cantrip_oracle as oracle;

/// "Reveal a card from your hand or the top card of your library. If you reveal a creature card this way, put it onto the
/// battlefield." (CR 701.20a, 608.2c-d): which of the two is chosen first, so that the top card is shown to nobody before it is
/// revealed (Eladamri may be gone by then, and with it the look at the top card). A card that can't enter stays where it is.
/// With an empty hand it is the top card, with an empty library a card from the hand, with neither nothing.
fn reveal_a_card_and_put_a_creature_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.hand_of(you).to_vec();
    let top = top_of_library(g, you, 1);
    let this = g.obj(item.object).card;
    let from_hand = !hand.is_empty() && (top.is_empty() || choose::one_of(g, you, item.object, vec![Label::Card(this, 0), Label::Card(this, 1)])? == 0);
    let revealed = if from_hand { choose::select(g, you, item.object, Purpose::Reveal, hand, select::cards(select::exactly(1)))? } else { top };
    let Some(&card) = revealed.first() else { return Ok(()) };
    g.reveal(you, &[card]);
    g.end_sentence();
    if g.chars(card).is(CardType::Creature) {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

/// The two creatures tapped are others, since Eladamri is tapped for the {T} (CR 118.3); a summoning-sick one will do (CR 302.6).
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(creature, None)],
    abilities: &[ability(
        cost("{G}").and(TAP).and(tap_untapped(2, another_untapped_creature_you_control)),
        reveal_a_card_and_put_a_creature_onto_the_battlefield,
        "{G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card of your library. If you reveal a creature card this way, put it onto the battlefield. Activate only during your turn.",
    )
    .condition(your_turn)],
    labels: &["A card from your hand", "The top card of your library"],
    ..oracle::ELADAMRI_KORVECDAL
};

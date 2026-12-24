use cantrip_api::*;
use cantrip_mechanics::{effects, learn, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless there are three or more Lesson cards
/// in your graveyard." The draw happens first and the Lesson count is read after it, as this resolves (CR 608.2c). Discarding
/// with an empty hand asks nothing (CR 701.9).
fn draw_then_discard_unless_three_lessons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    g.draw(player, 1);
    g.end_sentence();
    if learn::lesson_cards_in_graveyard(g, player) >= 3 {
        return Ok(());
    }
    cantrip_mechanics::discard_chosen(g, player, item.object, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::return_first_target_to_hand, "When this enchantment enters, return up to one target instant or sorcery card from your graveyard to your hand.")
            .targets(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD.optional()]),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_instant_or_sorcery),
            draw_then_discard_unless_three_lessons,
            "Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless there are three or more Lesson cards in your graveyard.",
        ),
    ],
    ..oracle::CHAKRA_MEDITATION
};

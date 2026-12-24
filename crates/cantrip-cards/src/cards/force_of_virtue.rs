use cantrip_api::*;
use cantrip_mechanics::not_your_turn;
use cantrip_mechanics::statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE;
use cantrip_oracle as oracle;

/// "a white card": a card that is white, read through this card's own colour words (CR 612.2).
fn white_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "If it's not your turn, you may exile a white card from your hand rather than pay this spell's mana cost" (CR 118.9):
/// the alternative cost is offered only during another player's turn.
/// "Creatures you control get +1/+1." is the static ability Gaea's Anthem uses.
pub static CARD: CardDef = CardDef {
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    ways: &[way(exile_from_hand(1, white_card), ZoneKind::Hand, "Exile a white card from your hand").condition(not_your_turn)],
    ..oracle::FORCE_OF_VIRTUE
};

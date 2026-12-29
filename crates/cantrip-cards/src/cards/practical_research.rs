use cantrip_api::*;
use cantrip_mechanics::draw_then_discard_two_unless_discarding;
use cantrip_oracle as oracle;

/// "Draw four cards. Then discard two cards unless you discard an instant or sorcery card." The player decides as the discard is made
/// (CR 608.2d) between one instant or sorcery card and two cards of any kind, an instant or sorcery card among the two or not. The
/// choice is offered with no such card in hand too, and then either answer discards two (`discard_two_unless_discarding`).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_then_discard_two_unless_discarding(g, item, 4, |chars| chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["Discard an instant or sorcery card", "Discard two cards"],
    ..oracle::PRACTICAL_RESEARCH
};

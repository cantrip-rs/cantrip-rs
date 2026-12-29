use cantrip_api::*;
use cantrip_mechanics::draw_then_discard_two_unless_discarding;
use cantrip_oracle as oracle;

/// "Draw three cards. Then discard two cards unless you discard an enchantment card." The player decides as the discard is made
/// (CR 608.2d) between one enchantment card and two cards of any kind; an enchantment
/// card may be one of the two (its ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_then_discard_two_unless_discarding(g, item, 3, |chars| chars.is(CardType::Enchantment))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["Discard an enchantment card", "Discard two cards"],
    ..oracle::THIRST_FOR_MEANING
};

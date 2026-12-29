use cantrip_api::*;
use cantrip_mechanics::draw_then_discard_two_unless_discarding;
use cantrip_oracle as oracle;

/// "Draw three cards. Then discard two cards unless you discard a basic land card." The player decides as the discard is made
/// (CR 608.2d) between one basic land card and two cards of any kind; a basic land card may be one of the two (the 2020-01-24 ruling
/// on Thirst for Meaning, which has the same wording).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw_then_discard_two_unless_discarding(g, item, 3, |chars| chars.is(CardType::Land) && chars.supertypes.basic)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    labels: &["Discard a basic land card", "Discard two cards"],
    ..oracle::THIRST_FOR_DISCOVERY
};

use cantrip_api::*;
use cantrip_mechanics::{choose, greatest_power};
use cantrip_oracle as oracle;

/// "Draw cards equal to the greatest power among creatures you control. You may cast a spell with mana value 5 or less from
/// your hand without paying its mana cost." The power is read as the spell resolves, of your creatures only; with none, or
/// none above 0, nothing is drawn (CR 208.1, 107.1b). Then the free cast, which may be a card just drawn: the spell is cast
/// during the resolution, its timing waived (CR 608.2g), and judged as the spell the card would be cast as - a split card's
/// half, an X of 0 (CR 709.3a, 107.3b) - for its mana value; it is cast for no mana, so no other alternative cost goes with
/// it, while additional costs are paid (CR 118.9a, 118.9d).
fn draw_then_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, item.controller);
    g.draw(item.controller, u32::try_from(greatest).unwrap_or(0));
    choose::may_cast_from_hand_free(g, item.controller, item.object, "", |_, _, way| way.mana_value <= 5)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_then_cast), ..oracle::RISHKARS_EXPERTISE };

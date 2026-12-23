use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R} for each card in your hand." (CR 106.4, 608.2h): one red for each card in its controller's hand as the spell
/// resolves, possibly none. The spell itself is on the stack by then, so it is not counted (CR 601.2a).
fn add_red_for_each_card_in_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.hand_of(item.controller).len();
    g.add_mana(item.controller, Mana::R, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], add_red_for_each_card_in_your_hand), ..oracle::INNER_FIRE };

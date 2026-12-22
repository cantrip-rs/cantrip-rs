use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::party;
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library, where X is three plus the number of creatures in your party. Put three of those cards
/// into your hand and the rest on the bottom of your library in a random order" (CR 700.8a). X is counted as the spell
/// resolves, among creatures you control on the battlefield; the three taken are chosen by the controller among the cards looked at.
fn look_at_party_plus_three_and_take_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = 3 + party::size(g, item.controller) as usize;
    look_at_top(g, item.controller, item.object, count, (3, 3), false, |_| true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], look_at_party_plus_three_and_take_three), ..oracle::SKYCLAVE_PLUNDER };

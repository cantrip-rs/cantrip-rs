use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Return any number of cards with different mana values from your graveyard to your hand. Put Seasons Past on the bottom
/// of its owner's library." (CR 608.2c-d, 202.3): chosen as the spell resolves, not targets (the ruling), and returned
/// together; the spell goes to the library instead of the graveyard (CR 608.2m).
fn return_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let graveyard = g.state().zone(Zone::graveyard(item.controller)).to_vec();
    let rule = select::cards(select::ANY_NUMBER).with(select::DIFFERENT_MANA_VALUES);
    let chosen = choose::select(g, item.controller, item.object, Purpose::ReturnToHand, graveyard, rule)?;
    g.return_to_hand(&chosen);
    g.end_sentence();
    g.put_into_library(&[item.object], LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_cards), ..oracle::SEASONS_PAST };

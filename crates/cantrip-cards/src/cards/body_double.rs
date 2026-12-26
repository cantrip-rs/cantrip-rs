use cantrip_api::*;
use cantrip_mechanics::{copy, graveyards};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature card in a graveyard" (CR 614.1c, 707.2): a choice, not a target (CR
/// 608.2d), so an opponent's graveyard is as available as your own. With no creature card in any graveyard nothing is asked.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = graveyards::creature_cards_in_graveyards(g).collect();
    copy::enter_as_copy_of_one_of(g, entry, &cards, |_, copy| copy, &copy::COPY_AS_ENTERS)
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::BODY_DOUBLE };

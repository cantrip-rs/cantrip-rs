use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Its controller may search their library for a basic land card, put it onto the battlefield, then shuffle.
/// Draw a card." If the land is no longer a legal target the spell does not resolve (CR 608.2b), and no card is drawn; otherwise it is destroyed,
/// its controller is asked whether to search (see `lands::destroy_target_its_controller_may_fetch_basic`), and the card is drawn.
fn destroy_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::destroy_target_its_controller_may_fetch_basic(g, item, 0, false)?;
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], destroy_and_draw), ..oracle::GEOMANCERS_GAMBIT };

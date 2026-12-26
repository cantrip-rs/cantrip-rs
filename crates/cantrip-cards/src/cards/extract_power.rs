use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Look at the top card of each player's library, then exile those cards face down. You may play them without paying their mana costs
/// for as long as they remain exiled" (CR 406.3, 601.3, 118.9): the cards go together, the spell's controller alone sees them, and a
/// land among them is played under the ordinary land-play rules (CR 305.1).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = library::top_card_of_each_library(g);
    let grant = PlayGrant { instead: Some(ManaCost::ZERO), lands: true, ..PlayGrant::CAST };
    library::exile_face_down_may_look_and_play(g, &cards, item.controller, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::EXTRACT_POWER };

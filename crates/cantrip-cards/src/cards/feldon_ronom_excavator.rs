use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Whenever Feldon is dealt damage, exile that many cards from the top of your library. Choose one of them. Until the end of your
/// next turn, you may play that card." The amount is the damage Feldon was dealt at once (`.damage_amount()`, CR 120.3, 603.2c);
/// the cards leave together, the controller chooses one of those that reached exile, and only that card can be played, a land
/// under the ordinary land-play rules (CR 305.1), until the cleanup step of the controller's next turn (CR 514.2).
fn exile_that_many_choose_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    library::exile_top_choose_one_may_play(g, item.controller, item.object, item.matched_damage_amount() as usize, grant)?;
    Ok(())
}

/// Haste is a core keyword (CR 702.10) and "can't block" is CR 604.1; both are kept here beside the printed text.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Haste, Keyword::CantBlock]),
    abilities: &[triggered(
        triggers::THIS_DEALT_DAMAGE,
        exile_that_many_choose_one,
        "Whenever Feldon is dealt damage, exile that many cards from the top of your library. Choose one of them. Until the end of your next turn, you may play that card.",
    )
    .damage_amount()],
    ..oracle::FELDON_RONOM_EXCAVATOR
};

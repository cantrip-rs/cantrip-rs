use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SlaveringNullsDiscard", "have that player discard a card?", "", "Discard", "Don't").no_default();

/// "you may have that player discard a card" (CR 603.5, 701.9b): this creature's controller decides as the ability resolves, and
/// then the damaged player (the trigger's subject) chooses the card.
fn may_have_that_player_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::that_player_discards_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        may_have_that_player_discard,
        "Whenever this creature deals combat damage to a player, if you control a Swamp, you may have that player discard a card.",
    )
    .condition(statics::you_control_a::<{ lands::sub(Subtype::Swamp) }>)],
    ..oracle::SLAVERING_NULLS
};

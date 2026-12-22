use cantrip_api::*;
use cantrip_mechanics::{effects, threshold, tokens};
use cantrip_oracle as oracle;

/// "Discard any number of cards, then draw that many cards. Then if there are seven or more cards in your graveyard, create a 3/2
/// red and white Spirit creature token." The graveyard is counted after the draw, with this card still on the stack, so it is not
/// one of the seven.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_any_number_then_draw(g, item.controller, item.object)?;
    if threshold(&*g, item.controller) {
        tokens::create(g, item.controller, &tokens::SPIRIT_3_2_RED_WHITE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ILLUMINATE_HISTORY };

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_3_2_RED_WHITE];

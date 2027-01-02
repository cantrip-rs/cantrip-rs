use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_oracle as oracle;

/// "Look at the top three cards of your library. You may reveal a creature or land card from among them and put it into your hand.
/// Put the rest on the bottom of your library in any order." (CR 401.4, 701.20e, 609.3)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature_or_land = |chars: &Chars| chars.is(CardType::Creature) || chars.is(CardType::Land);
    look_at_top(g, item.controller, item.object, 3, (0, 1), true, creature_or_land, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::ADVENTUROUS_IMPULSE };

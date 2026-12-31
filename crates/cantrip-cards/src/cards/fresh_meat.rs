use cantrip_api::*;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Create a 3/3 green Beast creature token for each creature put into your graveyard from the battlefield this turn." (CR 111.1,
/// 608.2h): your own creatures, tokens too, whoever controlled them and wherever the cards are now.
fn create_a_beast_for_each_creature_put_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = history::creatures_put_into_graveyard_this_turn(g, item.controller, false);
    tokens::create(g, item.controller, &tokens::BEAST_3_3, died)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], create_a_beast_for_each_creature_put_into_your_graveyard), ..oracle::FRESH_MEAT };

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];

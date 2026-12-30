use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, tokens};
use cantrip_oracle as oracle;

fn beasts_by_one_result_and_lands_by_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some([beasts, lands]) = choose::one_result_of_two_dice(g, item, 4)? else { return Ok(()) };
    tokens::create(g, item.controller, &tokens::BEAST_3_3, beasts.max(0) as u32)?;
    g.end_sentence();
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(lands.max(0) as u32)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], beasts_by_one_result_and_lands_by_the_other), ..oracle::WILD_ENDEAVOR };

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];

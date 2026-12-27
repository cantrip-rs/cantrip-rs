use cantrip_api::*;
use cantrip_mechanics::{library, permanents_with_subtype_you_control, select, tokens};
use cantrip_oracle as oracle;

/// "Search your library for up to two land cards, put them onto the battlefield tapped, then shuffle. Then if you control
/// three or more Deserts, create two 2/2 black Zombie creature tokens." (CR 701.23, 701.24, 608.2c): the Deserts are counted
/// after the search, those just found included (the ruling), whether or not it found any.
fn fetch_two_lands_then_zombies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::land_cards(select::up_to(2)), true)?;
    g.end_sentence();
    let desert = g.words(item.object).subtype(Subtype::Desert);
    if permanents_with_subtype_you_control(g, item.controller, desert) >= 3 {
        tokens::create(g, item.controller, &tokens::ZOMBIE, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], fetch_two_lands_then_zombies), ..oracle::HOUR_OF_PROMISE };

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];

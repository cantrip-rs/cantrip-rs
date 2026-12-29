use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::library::{self, Rest};
use cantrip_mechanics::select;
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. Put up to two land cards from among them onto the battlefield tapped and the
/// rest on the bottom of your library in a random order. If you put fewer than two lands onto the battlefield this way,
/// proliferate a number of times equal to the difference." (CR 701.20, 701.34a): a land that didn't enter was not put there,
/// and each proliferation is done with its own choice, one after another.
fn resolve(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::land_cards(select::up_to(2));
    let put = library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 6, rule, true, Rest::BottomRandom)?;
    for _ in put.len()..2 {
        g.end_sentence();
        effects::proliferate(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], resolve), ..oracle::EXPAND_THE_SPHERE };

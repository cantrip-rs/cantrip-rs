use cantrip_api::*;
use cantrip_mechanics::{effects, library, select};
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order. You gain 3 life." (CR 701.20a, 401.4, 119.3)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top_select(g, item.controller, item.object, 6, select::creature_cards(select::up_to(1)), true, library::Rest::BottomRandom)?;
    g.end_sentence();
    effects::gain_three_life(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BASIC_CONJURATION };

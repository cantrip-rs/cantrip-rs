use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::triggers::MAGECRAFT;
use cantrip_oracle as oracle;

/// "A land card" (CR 205.2a): the one card the player may reveal, chosen from the three looked at.
const LAND: Selection = Selection::of(select::up_to(1), &[select::LAND]).called("land");

/// "Magecraft — Whenever you cast or copy an instant or sorcery spell, look at the top three cards of your library. You may
/// reveal a land card from among them and put that card into your hand. Put the rest on the bottom of your library in any order."
/// (CR 207.2c, 603.2, 701.20a, 401.4): the land is chosen from the three looked at; the rest go to the bottom in an order the
/// player chooses.
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_select(g, item.controller, item.object, 3, LAND, true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(MAGECRAFT, look, "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, look at the top three cards of your library. You may reveal a land card from among them and put that card into your hand. Put the rest on the bottom of your library in any order.")],
    ..oracle::QUANDRIX_APPRENTICE
};

use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."
fn may_fetch_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, may_fetch_tapped, "When this enchantment enters, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        ability(cost("{2}{G}").and(SACRIFICE_THIS), effects::scry_two, "{2}{G}, Sacrifice this enchantment: Scry 2."),
    ],
    ..oracle::OMEN_OF_THE_HUNT
};

use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::{flashback, select};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal an instant or sorcery card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 701.20a.)
fn arcane_infusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::instant_or_sorcery_cards(select::up_to(1));
    look_at_top_select(g, item.controller, item.object, 4, rule, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], arcane_infusion),
    ways: &[flashback::way(cost("{3}{U}{R}"), "Flashback {3}{U}{R}")],
    ..oracle::ARCANE_INFUSION
};

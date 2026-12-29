use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::{mana, select};
use cantrip_oracle as oracle;

/// "Look at the top six cards of your library. You may reveal an instant or sorcery card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 701.20a.)
fn silundi_vision(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::instant_or_sorcery_cards(select::up_to(1));
    look_at_top_select(g, item.controller, item.object, 6, rule, true, Rest::BottomRandom)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    ..oracle::SILUNDI_ISLE
};

pub static CARD: CardDef = CardDef { spell: spell(&[], silundi_vision), back: Some(&BACK), ..oracle::SILUNDI_VISION };

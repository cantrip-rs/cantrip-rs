use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::triggers::{ward, DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY};
use cantrip_mechanics::{day_night, select};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. You may reveal a creature card with mana value 3 or less from among them and
/// put it into your hand. Put the rest on the bottom of your library in any order." (CR 401.4, 701.20a)
fn look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::up_to(1)).with(select::mana_value_at_most(3));
    look_at_top_select(g, item.controller, item.object, 4, rule, true, Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(day_night::becomes_day_as_enters),
    abilities: &[
        ward::<1>("Ward {1}"),
        triggered(
            DAY_BECOMES_NIGHT_OR_NIGHT_BECOMES_DAY,
            look,
            "Whenever day becomes night or night becomes day, look at the top four cards of your library. You may reveal a creature card with mana value 3 or less from among them and put it into your hand. Put the rest on the bottom of your library in any order.",
        ),
    ],
    ..oracle::GAVONY_DAWNGUARD
};

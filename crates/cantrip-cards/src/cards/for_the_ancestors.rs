use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top_select, Rest};
use cantrip_mechanics::{chosen_type, flashback, select, top_of_library};
use cantrip_oracle as oracle;

/// "Choose a creature type. Look at the top six cards of your library. You may reveal any number of cards of the chosen type from
/// among them and put the revealed cards into your hand. Put the rest on the bottom of your library in a random order." (CR 608.2d,
/// 701.20a.) "Cards of the chosen type", so a kindred card of it that is no creature is one too (CR 308.1).
fn for_the_ancestors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let looked = top_of_library(g, you, 6);
    let of_the_type: Vec<ObjectId> = looked.iter().copied().filter(|&card| g.chars(card).has_subtype(chosen)).collect();
    let mut rule = Selection::new(select::ANY_NUMBER);
    rule.among = (of_the_type != looked).then_some(of_the_type);
    look_at_top_select(g, you, item.object, looked.len(), rule, true, Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], for_the_ancestors),
    ways: &[flashback::way(cost("{3}{G}"), "Flashback {3}{G}")],
    ..oracle::FOR_THE_ANCESTORS
};

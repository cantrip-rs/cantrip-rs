use cantrip_api::*;
use cantrip_mechanics::{flashback, lands, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact, enchantment, or land. If a land was destroyed this way, its controller may search their library for up
/// to two basic land cards, put them onto the battlefield tapped, then shuffle. Otherwise, its controller may search their library
/// for a basic land card, put it onto the battlefield tapped, then shuffle." Whether it was a land and who controlled it are read as
/// it last was on the battlefield (CR 608.2h), and one that was not destroyed (indestructible, regenerated) is the "otherwise".
fn dire_strain_rampage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let (controller, land) = (g.controller(target), g.chars(target).is(CardType::Land));
    let destroyed = !g.destroy_all(&[target]).is_empty();
    let most = if destroyed && land { 2 } else { 1 };
    lands::each_may_search_basic_lands_together(g, &[(controller, most)], item.object, true)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_ENCHANTMENT_OR_LAND], dire_strain_rampage),
    ways: &[flashback::way(cost("{3}{R}{G}"), "Flashback {3}{R}{G}")],
    ..oracle::DIRE_STRAIN_RAMPAGE
};

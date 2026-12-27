use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, effects, flashback, targets};
use cantrip_oracle as oracle;

/// "You may put a land card": one, or none.
const UP_TO_ONE_LAND_CARD: Selection = Selection::of(select::up_to(1), &[select::LAND]).called("land");

/// "Mill five cards, then you may put a land card from your graveyard onto the battlefield tapped." (CR 701.17a): the land card
/// chosen from the whole graveyard, the milled cards among it, and none put when no land is there or the player declines.
fn mill_five_then_land_from_graveyard_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    g.mill(player, 5);
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let chosen = choose::select(g, player, item.object, Purpose::PutOntoBattlefield, graveyard, UP_TO_ONE_LAND_CARD)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield(card, player, true)?;
    }
    Ok(())
}

/// "Choose one —" (CR 700.2): destroy target artifact or enchantment, or the mill-and-land mode.
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact or enchantment.").targets(&[targets::ARTIFACT_OR_ENCHANTMENT]),
    mode(mill_five_then_land_from_graveyard_tapped, "Mill five cards, then you may put a land card from your graveyard onto the battlefield tapped."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ways: &[flashback::way(cost("{3}{R}{G}"), "Flashback {3}{R}{G}")],
    ..oracle::WRECK_AND_REBUILD
};

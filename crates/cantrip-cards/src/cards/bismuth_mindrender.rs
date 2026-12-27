use cantrip_api::*;
use cantrip_mechanics::{choose, devoid, effects, library, triggers};
use cantrip_oracle as oracle;

const CAST_FOR_LIFE: Question =
    Question::new("CastForLife", "cast it by paying life?", "Pay life equal to its mana value rather than pay its mana cost", "Cast it", "Don't cast it");

/// "You may cast that card by paying life equal to the spell's mana value rather than paying its mana cost" as the ability resolves
/// (CR 608.2g, 118.9, 119.4): the life is the one alternative cost, an {X} is 0 (CR 107.3b), additional costs are paid as usual and
/// the card's timing is waived. Only a way of casting it whose mana value the player has the life for is offered.
fn may_cast_it_for_life(g: &mut dyn Game, item: &StackItem, card: ObjectId) -> Result<(), Suspend> {
    let you = item.controller;
    let mut ways = g.cast_ways_during_resolution_by(card, you);
    // CR 119.4, 119.4b, 119.8: life is paid only by a player who has that much and can lose it; none can always be paid.
    let has = if g.can_lose_life(you) { g.state().player(you).life.max(0) as u32 } else { 0 };
    ways.retain(|w| w.mana_value <= has);
    if ways.is_empty() || !effects::ask_may(g, you, card, Purpose::Ask(&CAST_FOR_LIFE))? {
        return Ok(());
    }
    let Some(way) = choose::cast_way(g, you, card, ways)? else { return Ok(()) };
    g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), life: way.mana_value as u8, way: Some(way.way), ..CastTerms::default() })?;
    Ok(())
}

/// "That player exiles cards from the top of their library until they exile a nonland card. You may cast that card ..." (CR 701.13a):
/// the cards stay exiled, the nonland one too when it is not cast.
fn that_player_exiles_until_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if let Some(card) = library::exile_until_any_nonland(g, player, None) {
        may_cast_it_for_life(g, item, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        that_player_exiles_until_nonland,
        "Whenever this creature deals combat damage to a player, that player exiles cards from the top of their library until they exile a nonland card. You may cast that card by paying life equal to the spell's mana value rather than paying its mana cost.",
    )],
    ..oracle::BISMUTH_MINDRENDER
};

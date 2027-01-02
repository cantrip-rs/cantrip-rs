use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "You may cast an artifact spell from your hand or graveyard by paying life equal to its mana value rather than paying its mana
/// cost." (CR 118.9, 608.2g): cast as the ability resolves, an X in its cost being 0 (CR 107.3b). Only a card that could be cast
/// so is offered: its owner has that much life and can lose it (CR 119.4, 119.8), and none can always be paid (CR 119.4b).
/// The hand is hidden, so with a card in it the question is asked whatever is there.
fn may_cast_an_artifact_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let ways_of = |g: &mut dyn Game, card: ObjectId| -> Vec<CastWay> {
        let has = if g.can_lose_life(you) { g.state().player(you).life.max(0) as u32 } else { 0 };
        let mut ways = g.cast_ways_during_resolution_by(card, you);
        ways.retain(|way| way.mana_value <= has);
        ways.retain(|way| g.chars_as_cast(card, way.way, you).is(CardType::Artifact));
        ways
    };
    let mut shown = g.state().zone(Zone::hand(you)).to_vec();
    shown.extend(g.state().graveyard_cards(you));
    let mut castable = Vec::new();
    for &card in &shown {
        if !ways_of(g, card).is_empty() {
            castable.push(card);
        }
    }
    let chosen = choose::cards_from_kind(g, you, item.object, Purpose::CastFree, "artifact", shown, castable, 1, true)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let ways = ways_of(g, card);
    let Some(way) = choose::cast_way(g, you, card, ways)? else { return Ok(()) };
    g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), life: way.mana_value as u8, way: Some(way.way), ..CastTerms::default() })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_cast_an_artifact_for_life,
        "Lord of the Pyrrhian Legions \u{2014} Whenever Anrakyr the Traveller attacks, you may cast an artifact spell from your hand or graveyard by paying life equal to its mana value rather than paying its mana cost.",
    )],
    ..oracle::ANRAKYR_THE_TRAVELLER
};

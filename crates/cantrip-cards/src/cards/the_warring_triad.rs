use cantrip_api::*;
use cantrip_mechanics::{choose_color_for, impending, library, targets};
use cantrip_oracle as oracle;

/// "As long as there are fewer than eight cards in your graveyard": the graveyard of its controller, whom the control effects of
/// layer 2 have settled before this applies in layer 4 (CR 613.1b, 613.1d).
fn fewer_than_eight(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().zone(Zone::graveyard(q.controller(source))).len() < 8
}

/// "Target player adds one mana of any color": that player chooses the color as they add it (CR 106.1b, 608.2d). It has a
/// target and its cost moves a card from a library, so it is no mana ability (CR 605.1a).
fn target_player_adds_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    let color = choose_color_for(g, player, item.object, ColorUse::AddMana)?;
    g.add_mana(player, color.mana(), 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        fewer_than_eight,
        impending::not_a_creature,
        "As long as there are fewer than eight cards in your graveyard, The Warring Triad isn't a creature.",
    )],
    abilities: &[ability(TAP.and(library::mill_cost(1)), target_player_adds_one, "{T}, Mill a card: Target player adds one mana of any color. (Activate only as an instant.)")
        .targets(&[targets::PLAYER])
        .produces_mana()],
    ..oracle::THE_WARRING_TRIAD
};

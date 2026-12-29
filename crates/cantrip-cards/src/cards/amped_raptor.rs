use cantrip_api::*;
use cantrip_mechanics::{choose, effects, history, library, triggers};
use cantrip_oracle as oracle;

const CAST_FOR_ENERGY: Question = Question::new("CastForEnergy", "cast it by paying energy?", "Pay {E} equal to its mana value rather than its mana cost", "Cast it", "Don't cast it");

/// "You may cast that card by paying an amount of {E} equal to its mana value rather than paying its mana cost." (CR 107.14, 118.9,
/// 608.2g): the mana value is that of the spell as it would be cast - a face, an Adventure - so each way of casting it has its own
/// price, and only those the player can pay are offered (CR 608.2d); its X is 0 (CR 107.3b) and its additional costs are paid as usual.
fn may_cast_for_energy(g: &mut dyn Game, player: PlayerId, card: ObjectId) -> Result<(), Suspend> {
    let terms = CastTerms { energy: Some(0), caster: Some(player), ..CastTerms::default() };
    let energy = g.state().player(player).energy();
    let ways: Vec<CastWay> = g.cast_ways_during_resolution_as(card, terms).into_iter().filter(|way| way.mana_value <= energy).collect();
    if ways.is_empty() || !effects::ask_may(g, player, card, Purpose::Ask(&CAST_FOR_ENERGY))? {
        return Ok(());
    }
    if let Some(way) = choose::cast_way(g, player, card, ways)? {
        g.cast_during_resolution_as(card, CastTerms { energy: Some(way.mana_value), way: Some(way.way), ..terms })?;
    }
    Ok(())
}

/// "You get {E}{E}. Then if you cast it from your hand, exile cards from the top of your library until you exile a nonland card." (CR
/// 608.2c, 701.13a): the energy is gotten however it entered; the cards exiled and not cast stay in exile.
fn two_energy_then_exile_until_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::you_get_energy::<2>(g, item)?;
    g.end_sentence();
    if history::you_cast_it_from_your_hand(&*g, item.object, you)
        && let Some(card) = library::exile_until_any_nonland(g, you, None)
    {
        g.end_sentence();
        may_cast_for_energy(g, you, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        two_energy_then_exile_until_nonland,
        "When this creature enters, you get {E}{E} (two energy counters). Then if you cast it from your hand, exile cards from the top of your library until you exile a nonland card. You may cast that card by paying an amount of {E} equal to its mana value rather than paying its mana cost.",
    )],
    ..oracle::AMPED_RAPTOR
};

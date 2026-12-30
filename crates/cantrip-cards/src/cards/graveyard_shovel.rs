use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Target player exiles a card from their graveyard. If it's a creature card, you gain 2 life." (CR 608.2b, 608.2d, 701.13a):
/// the target player chooses exactly one card of their own graveyard. Whether it is a creature card is read before it is
/// exiled (CR 608.2h); nothing happens if the target is no longer legal (CR 608.2b).
fn target_player_exiles_a_card_then_you_gain_two_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let chosen = choose::select(g, player, item.object, Purpose::Exile, graveyard, select::cards(select::exactly(1)))?;
    let creature = chosen.iter().any(|&card| g.chars(card).types.has(CardType::Creature));
    g.exile_all(&chosen);
    g.end_sentence();
    if creature {
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP), target_player_exiles_a_card_then_you_gain_two_for_a_creature, "{2}, {T}: Target player exiles a card from their graveyard. If it's a creature card, you gain 2 life.")
        .targets(&[targets::PLAYER])],
    ..oracle::GRAVEYARD_SHOVEL
};

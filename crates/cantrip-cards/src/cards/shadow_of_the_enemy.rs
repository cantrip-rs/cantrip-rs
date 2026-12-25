use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Exile all creature cards from target player's graveyard. You may cast spells from among those cards for as long as they
/// remain exiled, and mana of any type can be spent to cast them." The creature cards there as the spell resolves leave together,
/// and each card that reaches exile, a new object (CR 400.7), may be cast for its own costs and timing while it stays there.
fn exile_creature_cards_and_allow_casting(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    g.end_sentence();
    for card in exiled {
        g.allow_play(card, item.controller, PlayGrant { any_type: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], exile_creature_cards_and_allow_casting),
    ..oracle::SHADOW_OF_THE_ENEMY
};

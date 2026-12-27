use cantrip_api::*;
use cantrip_mechanics::{chosen_type, players};
use cantrip_oracle as oracle;

/// "Each player chooses a creature type. Each player returns all creature cards of a type chosen this way from their graveyard
/// to the battlefield." (CR 101.4, 608.2d): each player in turn order, from the active player on, chooses a type knowing
/// those chosen before; then every creature card with any chosen type in any graveyard enters together, under its owner.
fn bidding(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<Subtype> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        chosen.push(chosen_type::creature_type_now(g, player, item.object)?);
        Ok(())
    })?;
    let returning: Vec<(ObjectId, PlayerId)> = everyone
        .iter()
        .flat_map(|&player| g.state().zone(Zone::graveyard(player)).iter().map(move |&card| (card, player)))
        .filter(|&(card, _)| {
            let chars = g.chars(card);
            chars.is(CardType::Creature) && chosen.iter().any(|&t| chars.has_subtype(t))
        })
        .collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], bidding), ..oracle::PATRIARCHS_BIDDING };

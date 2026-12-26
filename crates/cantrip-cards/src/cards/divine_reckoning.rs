use cantrip_api::*;
use cantrip_mechanics::{choose, effects, flashback, players, select};
use cantrip_oracle as oracle;

/// "Each player chooses a creature they control. Destroy the rest." (CR 101.4, 608.2d, 701.8a): in turn order each player chooses one of
/// their creatures, knowing what those before them chose, a player with one creature keeping it; it is not a target. Then every
/// other creature is destroyed at once.
fn each_player_keeps_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut kept: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &players, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        kept.extend(choose::select(g, who, item.object, Purpose::Keep, creatures, select::creature_permanents(select::as_many_as_can(1)))?);
        Ok(())
    })?;
    let rest: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|id| !kept.contains(id)).collect();
    g.destroy_all(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_player_keeps_a_creature),
    ways: &[flashback::way(cost("{5}{W}{W}"), "Flashback {5}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::DIVINE_RECKONING
};

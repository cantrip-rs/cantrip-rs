use cantrip_api::*;
use cantrip_mechanics::{choose, goad, players, select};
use cantrip_oracle as oracle;

/// "Each opponent chooses a creature they control. Tap and goad the chosen creatures" (CR 101.4, 608.2c, 701.15a, 701.26a): in
/// turn order from the active player each opponent chooses, knowing the choices made before theirs (a player with one creature has
/// no choice, one with none chooses nothing), and then one instruction taps and goads them all. A chosen creature that is tapped
/// already is goaded all the same.
fn tap_and_goad_a_creature_of_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let creatures = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        chosen.extend(choose::select(g, who, item.object, Purpose::Tap, creatures, select::creature_permanents(select::exactly(1)))?);
        Ok(())
    })?;
    instruction(g, |g| {
        g.tap_together(&chosen);
        for &creature in &chosen {
            goad::goad(g, item, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tap_and_goad_a_creature_of_each_opponent),
    splice: Some(Splice::onto_instant_or_sorcery(cost("{2}{U}{R}"))),
    ..oracle::FELL_BEASTS_SHRIEK
};

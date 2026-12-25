use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, defending player chooses an untapped creature they control. That creature blocks this creature this
/// turn if able." (CR 508.1, 509.1c): the defending player picks one of their untapped creatures, which must then block the Boars.
fn defending_player_chooses_a_blocker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defender) = g.defending_player(item.object) else { return Ok(()) };
    let candidates: Vec<Target> = g.permanents_of(defender).into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.obj(id).tapped)
        .map(Target::Object).collect();
    if let Some(Target::Object(creature)) = choose::one_target(g, defender, item.object, candidates,
        "Choose an untapped creature you control to block Crashing Boars this turn")? {
        effects::block_this_creature_this_turn_if_able(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, defending_player_chooses_a_blocker,
        "Whenever this creature attacks, defending player chooses an untapped creature they control. That creature blocks this creature this turn if able.")],
    ..oracle::CRASHING_BOARS
};

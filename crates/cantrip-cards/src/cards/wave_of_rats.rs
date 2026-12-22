use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, triggers};
use cantrip_oracle as oracle;

/// "If it dealt combat damage to a player this turn" (CR 603.4): this object did, any player, damage of 0 being none (CR 120.8).
fn dealt_combat_damage_to_a_player_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().damage_dealt().any(|d| d.source == asker.source && d.combat && d.amount > 0 && matches!(d.target, Target::Player(_)))
}

fn return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_what_it_became(g, item.object, false, &[])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            return_it,
            "When this creature dies, if it dealt combat damage to a player this turn, return it to the battlefield under its owner's control.",
        )
        .condition(dealt_combat_damage_to_a_player_this_turn),
    ],
    ways: &[blitz::way(mana("{4}{B}"), "Blitz {4}{B}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::WAVE_OF_RATS
};

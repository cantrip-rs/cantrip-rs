use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Tap all untapped creatures that player controls that didn't attack this turn" (CR 701.26a, 508.1): a creature declared as an
/// attacker this turn is left untapped, vigilance or not. The artifact then deals damage to that player equal to the creatures
/// that really became tapped this way (CR 120.3).
fn tap_creatures_that_didnt_attack_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !g.state().in_game(player) {
        return Ok(());
    }
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            !g.obj(id).tapped
                && g.controller(id) == player
                && g.chars(id).is(CardType::Creature)
                && !g.history().attacked_this_turn(id)
        })
        .collect();
    let tapped = effects::tap_and_count(g, &creatures);
    g.damage(item.object, Target::Player(player), tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::all_creatures, statics::have_vigilance, "All creatures have vigilance.")],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        tap_creatures_that_didnt_attack_then_damage,
        "At the beginning of each player's end step, tap all untapped creatures that player controls that didn't attack this turn. This artifact deals damage to the player equal to the number of creatures tapped this way.",
    )],
    ..oracle::ANGELS_TRUMPET
};

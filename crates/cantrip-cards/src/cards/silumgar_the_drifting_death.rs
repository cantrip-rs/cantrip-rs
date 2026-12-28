use cantrip_api::*;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Creatures defending player controls get -1/-1 until end of turn" (CR 508.5, 611.2c): the player the attacking Dragon (the
/// trigger's subject) attacks, or controls the planeswalker or protects the battle it attacks; the creatures that player controls
/// as this resolves and none that come later.
fn creatures_defending_player_controls_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    let Some(defending) = g.defending_player(dragon) else { return Ok(()) };
    effects::pump_creatures_where(g, item.object, |q, id| q.controller(id) == defending, -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        creatures_defending_player_controls_shrink,
        "Whenever a Dragon you control attacks, creatures defending player controls get -1/-1 until end of turn.",
    )],
    ..oracle::SILUMGAR_THE_DRIFTING_DEATH
};

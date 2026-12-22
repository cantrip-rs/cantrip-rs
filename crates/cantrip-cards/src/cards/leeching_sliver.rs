use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Defending player loses 1 life" (CR 508.5, 119.3): the player the attacking Sliver attacked, judged from the attack it made
/// (`defending_player`), with no life gained.
fn defending_player_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject
        && let Some(defending) = g.defending_player(attacker)
    {
        g.lose_life(defending, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Sliver) }>),
        defending_player_loses_1_life,
        "Whenever a Sliver you control attacks, defending player loses 1 life.",
    )],
    ..oracle::LEECHING_SLIVER
};

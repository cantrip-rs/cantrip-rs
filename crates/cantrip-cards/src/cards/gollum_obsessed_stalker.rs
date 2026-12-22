use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_oracle as oracle;

/// "Each opponent dealt combat damage this game by a creature named Gollum, Obsessed Stalker" (CR 120.3, 201.2a, 608.2h): every damage
/// event since the game began is read, its source judged as it was when it dealt the damage, whoever controlled it (the ruling) and
/// wherever it is now. Only a creature deals combat damage (CR 510.1), so its name alone is asked.
fn dealt_combat_damage_by_a_gollum(q: &dyn Query, player: PlayerId) -> bool {
    q.history().all().iter().filter_map(|r| DamageDealt::of(&r.event)).any(|d| {
        d.combat && d.amount > 0 && d.target == Target::Player(player) && d.chars(q).name == oracle::GOLLUM_OBSESSED_STALKER.name
    })
}

/// "... loses life equal to the amount of life you gained this turn" (CR 119.3): what was gained, losses not subtracted (the ruling);
/// the opponents lose it together.
fn damaged_opponents_lose_life_gained(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gained = g.history().life_gained(item.controller) as i32;
    let losses: Vec<(PlayerId, i32)> =
        g.state().opponents(item.controller).filter(|&p| dealt_combat_damage_by_a_gollum(g, p)).map(|p| (p, gained)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        damaged_opponents_lose_life_gained,
        "At the beginning of your end step, each opponent dealt combat damage this game by a creature named Gollum, Obsessed Stalker loses life equal to the amount of life you gained this turn.",
    )],
    ..oracle::GOLLUM_OBSESSED_STALKER
};

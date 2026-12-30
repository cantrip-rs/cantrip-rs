use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// Damage from creature sources to a player (CR 615.1, 109.2, 120.3): "prevent all damage that creatures would deal to players".
fn creature_damage_to_player(q: &dyn Query, _: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Player(_)) && prevention::damage_by_a_creature(q, d)
}

const CREATURE_DAMAGE_TO_PLAYERS: GrantedPreventionDef = GrantedPreventionDef {
    hint: "prevents all damage creatures would deal to players",
    damage: "damage",
    of_it: None,
    applies: creature_damage_to_player,
    portion: None,
    then: None,
    gain_prevented: false,
    text: "Prevent all damage that creatures would deal to players this turn.",
};

/// Until end of turn (CR 611.2a).
fn prevent_creature_damage_to_players(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_creature_damage_to_players),
    granted_preventions: &[CREATURE_DAMAGE_TO_PLAYERS],
    ..oracle::CHAMELEON_BLUR
};

use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target player dealt damage by this creature this turn" (CR 115.1, 120.2): combat damage or not, dealt by this object, so not by
/// what it was before it left and came back (CR 400.7).
fn player_dealt_damage_by_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Player(p) if q.history().damage_dealt().any(|d| d.source == asker.source && d.target == Target::Player(p)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{B}"), effects::target_player_loses_life::<1>, "{B}: Target player dealt damage by this creature this turn loses 1 life.")
        .targets(&[target(player_dealt_damage_by_this)])],
    ..oracle::WICKED_AKUBA
};

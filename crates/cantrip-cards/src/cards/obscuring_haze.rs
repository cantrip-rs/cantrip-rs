use cantrip_api::*;
use cantrip_mechanics::{commander, prevention};
use cantrip_oracle as oracle;

/// "Damage that would be dealt by creatures your opponents control" (CR 615.1, 611.2c): damage of any kind, to anything, whose
/// source is a creature an opponent of the caster controls as it would be dealt. The effect changes no characteristics, so a
/// creature that comes under an opponent's control later is covered and one that leaves it is not. A creature that has left the
/// battlefield is read as it last existed there (CR 608.2h).
fn by_opponents_creatures(q: &dyn Query, asker: &Asker, _: ObjectId, d: &DamageEvent) -> bool {
    prevention::damage_by_a_creature(q, d) && q.controller(d.source) != asker.controller
}

/// "Prevent all damage that would be dealt this turn by creatures your opponents control." (CR 615.1, 611.2a).
fn haze(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::None, 0, Shield::All);
    Ok(())
}

/// "If you control a commander, you may cast this spell without paying its mana cost." (CR 118.9, 601.2b, 903.3d).
pub static CARD: CardDef = CardDef {
    spell: spell(&[], haze),
    ways: &[way(Cost::NONE, ZoneKind::Hand, "Without paying its mana cost").condition(commander::you_control_a_commander)],
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents all damage your opponents' creatures would deal",
        applies: by_opponents_creatures,
        ..prevention::ANY_DAMAGE.text("Prevent all damage that would be dealt this turn by creatures your opponents control.")
    }],
    ..oracle::OBSCURING_HAZE
};

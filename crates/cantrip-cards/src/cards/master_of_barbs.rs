use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever one or more opponents are dealt noncombat damage" (CR 120.2, 603.2, 603.2c): damage dealt to an opponent of this
/// ability's controller that is not combat damage, and of more than zero (damage prevented or reduced to nothing is not
/// "dealt", `when_dealt_damage`). Damage dealt to several opponents at once is one batch, and the ability, `once_per_batch`,
/// triggers once for it.
fn noncombat_damage_to_an_opponent(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat && matches!(dealt.target, Target::Player(p) if q.state().opponents(me.controller).any(|o| o == p))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(noncombat_damage_to_an_opponent),
        effects::creatures_you_control_get::<1, 0>,
        "Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until end of turn.",
    )
    .once_per_batch()],
    ..oracle::MASTER_OF_BARBS
};

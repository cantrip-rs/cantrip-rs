use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature you control is dealt damage" (CR 120.2, 603.2c): the creature dealt the damage is the trigger's subject
/// and must be a creature under the ability's controller's control at the damage (`when_dealt_damage`). What several sources
/// deal it at once is one trigger for the total.
fn a_creature_you_control_is_dealt_damage(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt)
        if q.chars(hurt).is(CardType::Creature) && q.state().obj(hurt).controller == me.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(a_creature_you_control_is_dealt_damage),
        effects::plus_one_counter_on_that_permanent,
        "Whenever a creature you control is dealt damage, put a +1/+1 counter on it. (It must survive the damage to get the counter.)",
    )],
    ..oracle::RITE_OF_PASSAGE
};

use cantrip_api::*;
use cantrip_mechanics::level_up;
use cantrip_mechanics::statics::base_pt;
use cantrip_oracle as oracle;

/// "If a source would deal damage to you or a creature you control" (CR 615.1): a prevention effect of this static ability, while
/// it is on the battlefield (CR 604.1), of damage from any source to a player you are or to a creature you control on the battlefield.
fn to_you_or_a_creature_you_control(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    let to_you = matches!(d.target, Target::Player(p) if p == asker.controller);
    let to_your_creature = matches!(d.target, Target::Object(id)
        if q.is_on_battlefield(id) && q.controller(id) == asker.controller && q.chars(id).is(CardType::Creature));
    level_up::in_band::<1, { i32::MAX }>(q.state(), asker.source) && (to_you || to_your_creature)
}

/// "... prevent 1 of that damage" at LEVEL 1-4, "... prevent 2 of that damage" at LEVEL 5+ (CR 615.1): the amount prevented is
/// capped by the damage there is, so a 1-damage event is fully prevented at either band.
fn prevented(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> u32 {
    let most = if level_up::in_band::<5, { i32::MAX }>(q.state(), asker.source) { 2 } else { 1 };
    d.amount.min(most)
}

pub static CARD: CardDef = CardDef {
    abilities: &[level_up::ability(mana("{2}{W}"), "Level up {2}{W}")],
    statics: &[
        static_ability(Layer::PtSet, level_up::this_in_band::<1, 4>, base_pt::<1, 4>, "LEVEL 1-4: 1/4"),
        static_ability(Layer::PtSet, level_up::this_in_band::<5, { i32::MAX }>, base_pt::<2, 5>, "LEVEL 5+: 2/5"),
    ],
    preventions: &[PreventionDef {
        hint: "prevents 1 of the damage to you or your creatures (2 at LEVEL 5+)",
        applies: to_you_or_a_creature_you_control,
        amount: PreventionAmount::Relative(prevented),
        then: None,
    }],
    ..oracle::HEDRON_FIELD_PURISTS
};

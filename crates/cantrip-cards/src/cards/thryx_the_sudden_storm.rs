use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Spells you cast with mana value 5 or greater cost {1} less to cast" (CR 601.2f, 118.7a, 202.3e): judged on the spell as its
/// total cost is determined, an {X} counting as the X chosen; generic mana only. It works from the battlefield, so not for
/// Thryx's own casting (ruling).
fn big_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.controller(source) && q.mana_value(spell) >= 5 => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

/// "Spells you cast with mana value 5 or greater ... can't be countered" (CR 613.1f, 101.2, 109.5): a spell on the stack that
/// Thryx's controller cast, whoever controls it by now, however long it has been there (ruling: one there as Thryx arrives too).
/// A copy, or a spell taken over from another player, was not cast by them and can be countered (CR 707.10; Cunning
/// Nightbonder's ruling).
fn big_spells_you_cast(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone.is(ZoneKind::Stack)
        && q.mana_value(affected, so_far) >= 5
        && q.history().cast_of(affected).is_some_and(|cast| cast.player == q.controller(source))
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[big_spells_cost_one_less],
    statics: &[static_ability(
        Layer::Ability,
        big_spells_you_cast,
        statics::cant_be_countered,
        "Spells you cast with mana value 5 or greater can't be countered.",
    )
    .everywhere()],
    ..oracle::THRYX_THE_SUDDEN_STORM
};

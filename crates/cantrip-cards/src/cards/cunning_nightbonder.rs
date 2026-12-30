use cantrip_api::*;
use cantrip_mechanics::statics::cant_be_countered;
use cantrip_oracle as oracle;

/// "Spells with flash you cast cost {1} less to cast" (CR 601.2f, 118.7a, 702.8): a spell that has flash as it is cast, not one
/// only cast as though it had it. Generic mana only.
fn spells_with_flash_you_cast_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if player == q.controller(source) && q.chars(spell).keywords.has(Keyword::Flash) { CostDelta::less(1) } else { CostDelta::NONE }
}

/// "Spells with flash you cast ... can't be countered" (CR 101.2, 109.5, 701.6a, 702.8): a spell on the stack with flash that the
/// source's controller cast, whoever controls the spell by now (CR 112.2) - a copy, or a spell of another player's they took
/// over, was not cast by them (the ruling). Judged continuously (CR 611.3a), so one already on the stack as this arrives is
/// covered too.
fn spells_with_flash_you_cast(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone.is(ZoneKind::Stack)
        && so_far.keywords.has(Keyword::Flash)
        && q.history().cast_of(affected).is_some_and(|cast| cast.player == q.controller(source))
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[spells_with_flash_you_cast_cost_one_less],
    statics: &[static_ability(Layer::Ability, spells_with_flash_you_cast, cant_be_countered, "Spells with flash you cast can't be countered.").everywhere()],
    ..oracle::CUNNING_NIGHTBONDER
};

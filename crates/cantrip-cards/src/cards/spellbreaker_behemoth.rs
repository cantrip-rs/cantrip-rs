use cantrip_api::*;
use cantrip_mechanics::statics::cant_be_countered;
use cantrip_oracle as oracle;

/// "Creature spells you control with power 5 or greater" (CR 112.2, 608.2h): a creature spell on the stack that the source's
/// controller controls, judged on its power as it is on the stack (CR 613.1), so a spell that gets its power only from an effect on
/// the stack is covered as it arrives. Its own cast is covered by the keyword, not this.
fn creature_spells_with_power_five_or_greater_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let spell = q.state().obj(affected);
    spell.zone.kind() == ZoneKind::Stack
        && so_far.is(CardType::Creature)
        && so_far.power.is_some_and(|power| power >= 5)
        && spell.controller == q.state().obj(source).controller
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        creature_spells_with_power_five_or_greater_you_control,
        cant_be_countered,
        "Creature spells you control with power 5 or greater can't be countered.",
    )
    .everywhere()],
    ..oracle::SPELLBREAKER_BEHEMOTH
};

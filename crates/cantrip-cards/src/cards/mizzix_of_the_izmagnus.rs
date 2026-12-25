use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell with mana value greater than the number of experience counters you have" (CR
/// 603.2, 122.1, 202.3): a spell cast by the source's controller, an instant or sorcery, whose mana value as it stands on the stack
/// is more than the experience counters that player has as the spell is cast. That comparison is part of the trigger's event, not
/// an intervening if, so it is made once, as the spell is cast.
fn you_cast_instant_or_sorcery_with_mana_value_above_your_experience(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let you = me.controller;
    if *player != you || !(q.chars(*spell).is(CardType::Instant) || q.chars(*spell).is(CardType::Sorcery)) {
        return None;
    }
    if q.mana_value(*spell) > q.state().player(you).experience() { Fired::PLAIN } else { None }
}

/// "you get an experience counter" (CR 122.1): the trigger's controller gains one.
fn you_get_an_experience_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_experience(item.controller, 1);
    Ok(())
}

/// "Instant and sorcery spells you cast cost {1} less to cast for each experience counter you have." (CR 601.2f, 118.7a): a generic
/// reduction, by the experience counters the caster has as the cost is determined. Only the spells of Mizzix's own controller count,
/// through `instants_and_sorceries_you_cast_cost_less_by`.
fn instants_and_sorceries_cost_less_for_each_experience_counter(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    cost_reduction::instants_and_sorceries_you_cast_cost_less_by(q, source, player, costed, q.state().player(player).experience())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_instant_or_sorcery_with_mana_value_above_your_experience),
        you_get_an_experience_counter,
        "Whenever you cast an instant or sorcery spell with mana value greater than the number of experience counters you have, you get an experience counter.",
    )],
    cost_changes: &[instants_and_sorceries_cost_less_for_each_experience_counter],
    ..oracle::MIZZIX_OF_THE_IZMAGNUS
};

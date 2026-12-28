use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, spent, targets};
use cantrip_oracle as oracle;

/// "Each spell you cast that's a Demon, Horror, or Nightmare costs {1} less to cast." (CR 601.2f, 118.7a): once, however many
/// of the three it is; the types are words of this card's text (CR 612.2).
fn demons_horrors_and_nightmares_cost_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let first = cost_reduction::either_subtype_spells_you_cast::<1, { lands::sub(Subtype::Demon) }, { lands::sub(Subtype::Horror) }>(q, source, player, costed, targets);
    if first != CostDelta::NONE {
        return first;
    }
    cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Nightmare) }>(q, source, player, costed, targets)
}

/// "Whenever you cast a spell, if the amount of mana spent to cast it was less than its mana value" (CR 603.2, 603.4, 601.2h),
/// about the spell. Neither number changes once the spell is cast, so the "if" asked here is the one asked on resolution.
fn spell_you_cast_for_less_than_its_mana_value(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && spent::less_than_its_mana_value(q, *spell) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Target opponent loses life equal to the difference." (CR 119.3, 608.2h): of the mana value the spell has, or last had on the
/// stack, and the mana spent on it.
fn lose_the_difference(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let difference = g.mana_value(spell).saturating_sub(g.obj(spell).spent.total());
    if let Target::Player(opponent) = item.target(0) {
        g.lose_life(opponent, difference as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[demons_horrors_and_nightmares_cost_less],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, spell_you_cast_for_less_than_its_mana_value),
        lose_the_difference,
        "Whenever you cast a spell, if the amount of mana spent to cast it was less than its mana value, target opponent loses life equal to the difference.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::ANCIENT_CELLARSPAWN
};

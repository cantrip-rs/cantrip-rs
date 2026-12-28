use cantrip_api::*;
use cantrip_mechanics::targets::power_or_last_known;
use cantrip_oracle as oracle;

/// "You may cast colorless spells and artifact spells as though they had flash" (CR 601.3b, 702.8a): its controller's spells,
/// each judged as the spell that would be cast (CR 601.3e). A land is never cast (CR 305.1).
fn colorless_or_artifact_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    let chars = q.chars(spell);
    caster == asker.controller && (chars.colors.is_empty() || chars.is(CardType::Artifact))
}

/// "The amount of mana spent to cast that spell is greater than Liberator's power" (CR 601.2h, 603.4): all of the mana paid,
/// additional costs too, against Liberator's power now, or as it last was on the battlefield.
fn more_spent_than_power(q: &dyn Query, spell: ObjectId, liberator: ObjectId) -> bool {
    i64::from(q.obj(spell).spent.total()) > i64::from(power_or_last_known(q, liberator))
}

/// "Whenever you cast a spell, if the amount of mana spent to cast that spell is greater than Liberator's power" (CR 603.2,
/// 603.4), about the spell, so that the "if" is asked again as the ability resolves.
fn you_cast_a_spell_with_more_mana_than_its_power(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && more_spent_than_power(q, *spell, me.source) => {
            Fired::about(Target::Object(*spell))
        }
        _ => None,
    }
}

/// "Put a +1/+1 counter on Liberator", if the "if" is still true (CR 603.4).
fn grow_if_still_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    if more_spent_than_power(g, spell, item.object) {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[colorless_or_artifact_spell_you_cast],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_more_mana_than_its_power),
        grow_if_still_more,
        "Whenever you cast a spell, if the amount of mana spent to cast that spell is greater than Liberator's power, put a +1/+1 counter on Liberator.",
    )],
    ..oracle::LIBERATOR_URZAS_BATTLETHOPTER
};

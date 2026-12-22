use cantrip_api::*;
use cantrip_mechanics::{bushido, targets};
use cantrip_oracle as oracle;

/// "Put a training counter on target creature. That creature gains bushido 1 and becomes a Samurai in addition to its other
/// creature types" (CR 611.2a): with no duration it lasts for as long as the creature is there, whatever becomes of the counter.
fn train(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Training, 1);
    g.end_sentence();
    let samurai = g.words(item.object).subtype(Subtype::Samurai);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
        g.add_effect(item.object, creature, EffectKind::AddSubtype(samurai), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)"),
        ability(cost("{1}{W}").and(TAP), train,
            "{1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and becomes a Samurai in addition to its other creature types. Activate only as a sorcery.")
            .targets(&[targets::CREATURE])
            .sorcery_speed(),
    ],
    delayed: &[bushido::trigger::<1>("Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)")],
    ..oracle::SENSEI_GOLDEN_TAIL
};

use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature blocks a creature, put four fungus counters on that creature. The creature gains [the untap ban]
/// and [the upkeep removal]" (CR 122.1, 613.1f, 603.2): the creature it blocked, as this resolves; a creature that has left
/// the battlefield gets nothing (CR 400.7). The abilities it gains are the card's delayed abilities 0 and 1, for as long as
/// the creature stays (CR 611.2c).
fn four_fungus_counters_and_grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(blocked) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(blocked) {
        return Ok(());
    }
    let this = item.ability.card;
    g.add_counters(blocked, CounterKind::Fungus, 4);
    g.end_sentence();
    instruction(g, |g| {
        g.add_effect(item.object, blocked, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::Indefinite);
        g.add_effect(item.object, blocked, EffectKind::AddAbility(AbilityRef::delayed(this, 1)), Duration::Indefinite);
    });
    Ok(())
}

/// "This creature doesn't untap during your untap step if it has a fungus counter on it" (CR 502.3): the creature itself,
/// while it has a fungus counter. A granted static ability of the creature it is on (CR 613.1f).
fn itself_with_a_fungus_counter(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(affected).counters(CounterKind::Fungus) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
        four_fungus_counters_and_grant,
        "Whenever this creature blocks a creature, put four fungus counters on that creature. The creature gains \"This creature doesn't untap during your untap step if it has a fungus counter on it\" and \"At the beginning of your upkeep, remove a fungus counter from this creature.\"",
    )],
    delayed: &[
        // Delayed ability 0: "At the beginning of your upkeep, remove a fungus counter from this creature." (its controller's
        // upkeep, CR 109.5).
        triggered(
            triggers::YOUR_UPKEEP,
            effects::remove_a_counter_from_this::<{ CounterKind::Fungus as usize }>,
            "At the beginning of your upkeep, remove a fungus counter from this creature.",
        ),
        // Delayed ability 1: "This creature doesn't untap during your untap step if it has a fungus counter on it."
        granted_static_ability(
            Layer::Ability,
            itself_with_a_fungus_counter,
            statics::does_not_untap,
            "This creature doesn't untap during your untap step if it has a fungus counter on it.",
        ),
    ],
    ..oracle::MINDBENDER_SPORES
};

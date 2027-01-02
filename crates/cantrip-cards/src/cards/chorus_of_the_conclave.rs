use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::enters_with_x_counters;
use cantrip_oracle as oracle;

/// "As an additional cost to cast creature spells, you may pay any amount of mana" (CR 601.2b, 601.2f, 118.8a): its controller's
/// creature spells, however they are cast; each Chorus asks for an amount of its own.
fn your_creature_spells(q: &dyn Query, source: ObjectId, player: PlayerId, spell: ObjectId) -> bool {
    q.controller(source) == player && q.chars(spell).is(CardType::Creature)
}

/// "That creature enters": the spell paid for enters from the stack, and a copy of it (CR 707.10) as the token it becomes, which was
/// nowhere before (CR 608.3f, 111.1).
fn enters(_: &dyn Query, _: &Asker, creature: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.object == creature && z.to.is(ZoneKind::Battlefield))
}

/// Forestwalk is the core's.
pub static CARD: CardDef = CardDef {
    cost_options: &[CostOption {
        applies: your_creature_spells,
        cost: Cost::mana(mana("{1}")),
        change: CostDelta::NONE,
        any_number: Some(0),
    }],
    // "If you do, that creature enters with that many additional +1/+1 counters on it" (CR 614.1c): the amount is the number paid.
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        enters,
        enters_with_x_counters,
        "enters with that many additional +1/+1 counters",
    )
    .of_the_permanent_it_becomes()
    .text("that creature enters with that many additional +1/+1 counters on it.")],
    ..oracle::CHORUS_OF_THE_CONCLAVE
};

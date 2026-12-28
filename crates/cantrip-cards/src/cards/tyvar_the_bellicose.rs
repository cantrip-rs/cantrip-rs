use cantrip_api::*;
use cantrip_mechanics::triggers::you_attack_with_a_creature_of_subtype;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "Whenever a mana ability of this creature resolves" (CR 605.1, 605.3b, 605.4a): an activated one, with {T} or without, or a
/// triggered one, whoever controls it, also one that added no mana. "The amount of mana this creature produced" is what that ability
/// added, of every type, once replacement effects have changed it (CR 106.12b); mana another permanent adds for the same tap is not
/// this creature's (CR 106.3). The trigger is no mana ability itself (CR 605.1b: it adds no mana), so it waits for the next time a
/// player would receive priority (CR 603.3).
fn mana_ability_of_this_resolves(_: &dyn Query, this: ObjectId, event: &Event) -> Option<Fired> {
    let (source, _, produced) = event.mana_ability_resolved()?;
    (source == this).then(|| Fired { subject: Target::None, data: [produced.total(), 0] })
}

/// "Each creature you control has '...'" (CR 613.1f), Tyvar among them. "This ability triggers only once each turn" counts each instance
/// on its own (CR 113.2c): each creature's, and a second or a new Tyvar's is another ability (the rulings).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Elf) }>),
        effects::they_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
        "Whenever one or more Elves you control attack, they gain deathtouch until end of turn.",
    )
    .once_per_batch()],
    delayed: &[triggered(
        when(EventMask::MANA_ABILITY_RESOLVED, mana_ability_of_this_resolves),
        effects::that_many_counters_on_self::<{ CounterKind::PlusOne as usize }>,
        "Whenever a mana ability of this creature resolves, put a number of +1/+1 counters on it equal to the amount of mana this creature produced. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        statics::grant_delayed_ability,
        "Each creature you control has \"Whenever a mana ability of this creature resolves, put a number of +1/+1 counters on it equal to the amount of mana this creature produced. This ability triggers only once each turn.\"",
    )],
    ..oracle::TYVAR_THE_BELLICOSE
};

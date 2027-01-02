use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, next_creature_counter};
use cantrip_oracle as oracle;

/// "The next creature spell you cast this turn can be cast as though it had flash. That spell can't be countered. That creature
/// enters with an additional +1/+1 counter on it." (CR 601.3b, 702.8a, 101.2, 611.2c, 614.1c, 614.12): all three about the first
/// creature spell cast after this resolves, whether or not it needed the flash. The counter is a replacement effect and no
/// trigger, so several Savage Summonings each add one to the same spell (the ruling).
fn summoning(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = SpellsNamed::WithType(TypeSet::of(&[CardType::Creature]));
    g.add_player_effect(item.controller, item.object, EffectKind::NextSpellAsThoughFlash(creature), Duration::EndOfTurn);
    g.end_sentence();
    let cast_already = lasting_rules::creature_spells_cast_this_turn(g, item.controller).len() as u32;
    g.add_lasting_rule_with_value(item, 0, Target::None, cast_already, Duration::EndOfTurn);
    g.end_sentence();
    let enters = EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: cast_already, player: None };
    g.add_player_effect(item.controller, item.object, enters, Duration::EndOfTurn);
    Ok(())
}

/// "That creature enters" (CR 614.12): the spell, as it becomes a permanent.
fn that_spell_enters(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Stack)
            && z.to.is(ZoneKind::Battlefield)
            && lasting_rules::the_next_creature_spell_you_cast(q, asker, Target::None, z.object))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], summoning),
    lasting_rules: &[LastingRule {
        text: "That spell can't be countered.",
        rule: LastingRuleKind::CantBeCountered,
        applies: lasting_rules::the_next_creature_spell_you_cast,
    }],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        that_spell_enters,
        next_creature_counter::add_a_counter,
        "enters with an additional +1/+1 counter on it",
    )
    .text("That creature enters with an additional +1/+1 counter on it.")],
    ..oracle::SAVAGE_SUMMONING
};

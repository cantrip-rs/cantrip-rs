use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// A creature spell, as it was cast.
fn creature(chars: &Chars) -> bool {
    chars.is(CardType::Creature)
}

/// The mana Biophagus's ability made that was spent to cast `spell`, if it was a creature spell as it was cast (CR 601.2i,
/// 106.6): one counter for each (the ruling), whoever made and spent it.
fn counters_for(q: &dyn Query, spell: ObjectId) -> u32 {
    mana::riding_mana_spent_on_a_spell(q, spell, q.card_id(&CARD), creature)
}

/// "That creature enters with an additional +1/+1 counter on it" (CR 614.1c, 122.6, 614.12): the permanent the spell becomes.
fn the_spell_enters_with_its_mana(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Battlefield) && counters_for(q, z.object) > 0)
}

fn add_the_counters(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += counters_for(q, z.object) as i32;
    }
}

/// "Add one mana of any color" (CR 605.1a). "If this mana is spent to cast a creature spell, that creature enters with an
/// additional +1/+1 counter on it" is an effect of the mana, not a triggered ability (CR 603.1).
fn add_mana(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    mana::add_mana_with_a_standing_rule_of(g, asker, color, card);
    Ok(())
}

const IF_SPENT: &str = "If this mana is spent to cast a creature spell, that creature enters with an additional +1/+1 counter on it.";

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).by(add_mana).when_spent(0),
        "Genomic Enhancement \u{2014} {T}: Add one mana of any color. If this mana is spent to cast a creature spell, that creature enters with an additional +1/+1 counter on it.",
    )],
    // What rides the mana (`Adds::when_spent`), so that it is told apart in the pool, its payment and the history. It never
    // triggers: the replacement effect does what the text says.
    delayed: &[triggered(when_asked(EventMask::SPELL_CAST, |_, _, _| None), no_effect, IF_SPENT)],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        the_spell_enters_with_its_mana,
        add_the_counters,
        "enters with additional +1/+1 counters",
    )
    .text(IF_SPENT)],
    ..oracle::BIOPHAGUS
};

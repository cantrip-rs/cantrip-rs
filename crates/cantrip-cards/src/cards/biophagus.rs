use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// The mana Biophagus's ability made that was spent to cast `spell`, if it was a creature spell as it was cast (CR 601.2i,
/// 106.6): one counter for each (the ruling), whoever made and spent it.
fn counters_for(q: &dyn Query, spell: ObjectId) -> u32 {
    if !q.history().cast_of(spell).is_some_and(|cast| cast.is(CardType::Creature)) {
        return 0;
    }
    history::riding_mana_spent_to_cast(q, spell, q.card_id(&CARD)).map(|(_, mana)| mana).sum()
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
/// additional +1/+1 counter on it" is an effect of the mana, not a triggered ability (CR 603.1): one for the game counts all
/// such mana.
fn add_mana(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    let rule = EffectKind::ReplacementRule { card: g.card_id(&CARD), index: 0, value: 0, player: None };
    if !g.state().effects.iter().any(|e| e.kind == rule) {
        g.add_player_effect(asker.controller, asker.source, rule, Duration::Indefinite);
    }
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

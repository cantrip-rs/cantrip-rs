use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// A multicolored creature spell (CR 105.2b), as it was cast.
fn multicolored_creature(chars: &Chars) -> bool {
    chars.is(CardType::Creature) && chars.colors.0.count_ones() >= 2
}

/// "That creature enters with an additional +1/+1 counter on it" (CR 614.1c, 122.6, 614.12): one for each such mana.
fn counters_for(q: &dyn Query, spell: ObjectId) -> u32 {
    mana::riding_mana_spent_on_a_spell(q, spell, q.card_id(&CARD), multicolored_creature)
}

fn the_spell_enters_with_its_mana(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z) if z.from.is(ZoneKind::Stack) && z.to.is(ZoneKind::Battlefield) && counters_for(q, z.object) > 0)
}

fn add_the_counters(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += counters_for(q, z.object) as i32;
    }
}

fn add_mana(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    mana::add_mana_with_a_standing_rule_of(g, asker, color, card);
    Ok(())
}

const IF_SPENT: &str = "If that mana is spent on a multicolored creature spell, that creature enters with an additional +1/+1 counter on it.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(
            cost("{1}, {T}"),
            add_any_color(1).by(add_mana).when_spent(0),
            "{1}, {T}: Add one mana of any color. If that mana is spent on a multicolored creature spell, that creature enters with an additional +1/+1 counter on it.",
        ),
    ],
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
    ..oracle::GUILDMAGES_FORUM
};

use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Each creature you control that's a Wolf or a Werewolf enters ..." (CR 614.1d, 614.12): a creature, card or token, that is about
/// to enter under this permanent's controller as either type, both of them words of this card's text (CR 612.2).
fn a_wolf_or_werewolf_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let words = q.words(asker.source);
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield) && z.controller == asker.controller && {
            let entering = q.chars(z.object);
            entering.is(CardType::Creature)
                && (entering.has_subtype(words.subtype(Subtype::Wolf)) || entering.has_subtype(words.subtype(Subtype::Werewolf)))
        })
}

/// "... with an additional +1/+1 counter on it" (CR 122.6a): one, for a Werewolf Wolf too (the ruling).
fn add_a_counter(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 1;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        a_wolf_or_werewolf_enters_under_you,
        add_a_counter,
        "enters with an additional +1/+1 counter",
    )],
    abilities: &[ability(loyalty(-2), tokens::create_a_wolf, "\u{2212}2: Create a 2/2 green Wolf creature token.")],
    ..oracle::ARLINN_VOICE_OF_THE_PACK
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];

use cantrip_api::*;
use cantrip_mechanics::{effects, party, triggers};
use cantrip_oracle as oracle;

/// "Cleric, Rogue, Warrior, and Wizard spells" (CR 601.3e): a spell, as it would be cast, of any of the four creature types, a creature
/// or not, each word read through this card's text (CR 612.2).
fn cleric_rogue_warrior_or_wizard(q: &dyn Query, asker: &Asker, spell: ObjectId) -> bool {
    let (words, chars) = (q.words(asker.source), q.chars(spell));
    [Subtype::Cleric, Subtype::Rogue, Subtype::Warrior, Subtype::Wizard].into_iter().any(|class| chars.has_subtype(words.subtype(class)))
}

/// "Put a +1/+1 counter on each creature you control and those creatures gain deathtouch until end of turn." (CR 608.2, 611.2c): the
/// creatures there are as the ability resolves, one instruction on them all.
fn counters_and_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = g.permanents_of(item.controller);
    creatures.retain(|&id| g.chars(id).is(CardType::Creature));
    instruction(g, |g| {
        effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
        for &creature in &creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(cleric_rogue_warrior_or_wizard, None)],
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        counters_and_deathtouch,
        "At the beginning of combat on your turn, if you have a full party, put a +1/+1 counter on each creature you control and those creatures gain deathtouch until end of turn.",
    )
    .condition(party::you_have_a_full_party)],
    ..oracle::NALIA_DEARNISE
};

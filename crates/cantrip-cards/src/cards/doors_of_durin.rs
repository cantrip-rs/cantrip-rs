use cantrip_api::*;
use cantrip_mechanics::combat::choose_attack_target;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "Reveal",
    "reveal the top card of your library?",
    "A creature card is put onto the battlefield tapped and attacking",
    "Reveal it",
    "Don't reveal it",
);

/// "Scry 2, then you may reveal the top card of your library. If a creature card is revealed this way, put it onto the
/// battlefield tapped and attacking. Until your next turn, it gains trample if you control a Dwarf and hexproof if you control
/// an Elf." (CR 701.22a, 701.20a, 508.4, 611.2a): the controller chooses what it attacks. Whether they control a Dwarf or an
/// Elf is looked at once, after it has entered, so a Dwarf or Elf that just entered counts (the ruling).
fn scry_reveal_and_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::scry(g, item, 2)?;
    g.end_sentence();
    let Some(top) = library::may_reveal_top_card(g, item, &REVEAL)? else { return Ok(()) };
    if !g.chars(top).is(CardType::Creature) {
        return Ok(());
    }
    // With nothing to attack it enters tapped all the same (CR 508.4a).
    let defender = choose_attack_target(g, you, item.object)?.unwrap_or(Target::None);
    let entered = g.put_onto_battlefield_attacking(top, you, defender, &[])?;
    g.end_sentence();
    if !g.is_on_battlefield(entered) {
        return Ok(());
    }
    let words = g.words(item.object);
    let (dwarf, elf) = (words.subtype(Subtype::Dwarf), words.subtype(Subtype::Elf));
    let mine = g.permanents_of(you);
    let trample = mine.iter().any(|&id| g.chars(id).has_subtype(dwarf));
    let hexproof = mine.iter().any(|&id| g.chars(id).has_subtype(elf));
    let until = Duration::UntilNextTurnOf(you);
    instruction(g, |g| {
        if trample {
            g.add_effect(item.object, entered, EffectKind::AddKeywords(Keywords::of(&[Keyword::Trample])), until);
        }
        if hexproof {
            g.add_effect(item.object, entered, EffectKind::AddKeywords(Keywords::of(&[Keyword::Hexproof])), until);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_ATTACK,
        scry_reveal_and_attack,
        "Whenever you attack, scry 2, then you may reveal the top card of your library. If a creature card is revealed this way, put it onto the battlefield tapped and attacking. Until your next turn, it gains trample if you control a Dwarf and hexproof if you control an Elf.",
    )],
    ..oracle::DOORS_OF_DURIN
};

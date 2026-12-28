use cantrip_api::*;
use cantrip_mechanics::{copy, library, triggers};
use cantrip_oracle as oracle;

const REVEAL: Question = Question::new(
    "RevealTopCard",
    "reveal the top card of your library?",
    "If it's a creature card, this creature becomes a copy of it until end of turn, with flying",
    "Reveal it",
    "Don't",
);

/// "You may reveal the top card of your library. If you reveal a creature card this way, this creature becomes a copy of that card until
/// end of turn, except it has flying" (CR 701.20, 707.9a, 608.2d): asked whatever the card is, and it stays on top.
fn may_reveal_a_creature_to_become(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = library::may_reveal_top_card(g, item, &REVEAL)? else { return Ok(()) };
    if g.chars(top).is(CardType::Creature) {
        copy::this_becomes_a_copy_of(g, item, top, |copied| copied.with_keyword(Keyword::Flying), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop],
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        may_reveal_a_creature_to_become,
        "At the beginning of each combat, you may reveal the top card of your library. If you reveal a creature card this way, this creature becomes a copy of that card until end of turn, except it has flying.",
    )],
    ..oracle::VESUVAN_DRIFTER
};

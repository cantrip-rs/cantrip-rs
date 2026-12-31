use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

static BATTLEFIELD: Question = Question::new(
    "PutSeaCreatureOntoBattlefield",
    "put it onto the battlefield?",
    "Only a Kraken, Leviathan, Octopus, or Serpent creature card is. If you don't, you may put it on the bottom of your library instead",
    "Put it there",
    "Don't",
);

static BOTTOM: Question = Question::new(
    "PutTopOnBottom",
    "put it on the bottom of your library?",
    "The card you looked at stays on top of your library if you don't",
    "Put it on the bottom",
    "Leave it on top",
);

fn you_would_scry(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Scry(s) if s.player == asker.controller)
}

/// "... scry that many cards plus one instead" (CR 614.1a, 701.22a).
fn scry_one_more(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Scry(s) = proposal {
        s.count = s.count.saturating_add(1);
    }
}

/// The creature types are words of this card's text (CR 612). The bottom is offered of any card still in the library, one that is
/// none of these or can't enter included; declined, it stays on top (the 2022-12-02 ruling).
fn look_at_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let kinds = [Subtype::Kraken, Subtype::Leviathan, Subtype::Octopus, Subtype::Serpent].map(|t| words.subtype(t));
    let wanted = |c: &Chars| c.is(CardType::Creature) && kinds.iter().any(|&t| c.has_subtype(t));
    let looked = library::look_at_top_may_put_onto_battlefield(g, item, wanted, Purpose::Ask(&BATTLEFIELD), false)?;
    if let Some(top) = looked.filter(|&top| is_live(g, top))
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&BOTTOM))?
    {
        g.put_into_library(&[top], LibraryPlace::Bottom);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G/U}"),
        look_at_the_top_card,
        "{3}{G/U}: Look at the top card of your library. If it's a Kraken, Leviathan, Octopus, or Serpent creature card, you may put it onto the battlefield. If you don't put the card onto the battlefield, you may put it on the bottom of your library.",
    )],
    replacements: &[replacement(ReplacementKind::Scry, you_would_scry, scry_one_more, "scry one card more")],
    ..oracle::KENESSOS_PRIEST_OF_THASSA
};

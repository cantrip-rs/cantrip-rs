use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// Which of the four kinds "a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card" a card is, each a word of the text
/// (CR 612.2).
fn is_kind(q: &dyn Query, source: ObjectId, card: ObjectId, slot: usize) -> bool {
    let kind = [Subtype::Cleric, Subtype::Rogue, Subtype::Warrior, Subtype::Wizard][slot];
    q.chars(card).has_subtype(q.words(source).subtype(kind))
}

/// One card of each kind at most; a card of several kinds fills whichever one lets the others be taken too.
fn one_cleric_rogue_warrior_and_wizard(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, 4, |card, slot| is_kind(q, choice.source, card, slot))
}

const KINDS: Part = select::part(&(one_cleric_rogue_warrior_and_wizard as SelectFn), 0, "one of each kind");

/// "Whenever this creature attacks, look at the top four cards of your library. You may reveal a Cleric card, a Rogue card, a
/// Warrior card, and/or a Wizard card from among them and put those cards into your hand. Put the rest on the bottom of your
/// library in a random order." (CR 701.20a, 401.4)
fn look_at_four_for_a_cleric_rogue_warrior_and_wizard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(4)).with(KINDS).called("Cleric, Rogue, Warrior, and/or Wizard card");
    library::look_at_top_select(g, item.controller, item.object, 4, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        look_at_four_for_a_cleric_rogue_warrior_and_wizard,
        "Whenever this creature attacks, look at the top four cards of your library. You may reveal a Cleric card, a Rogue card, a Warrior card, and/or a Wizard card from among them and put those cards into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::HARPER_RECRUITER
};

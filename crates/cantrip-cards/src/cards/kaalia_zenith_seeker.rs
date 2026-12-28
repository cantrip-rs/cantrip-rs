use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// Which of the three kinds "an Angel card, a Demon card, and/or a Dragon card" a card is, each a word of the text (CR 612.2).
fn is_kind(q: &dyn Query, source: ObjectId, card: ObjectId, slot: usize) -> bool {
    let kind = [Subtype::Angel, Subtype::Demon, Subtype::Dragon][slot];
    q.chars(card).has_subtype(q.words(source).subtype(kind))
}

/// One card of each kind at most; a card of several counts as the one you choose (the ruling).
fn one_angel_demon_and_dragon(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    select::one_card_to_a_slot(choice, 3, |card, slot| is_kind(q, choice.source, card, slot))
}

const KINDS: Part = select::part(&(one_angel_demon_and_dragon as SelectFn), 0, "one of each kind");

/// "Look at the top six cards of your library. You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and
/// put them into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4)
fn look_at_six_for_angel_demon_and_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(3)).with(KINDS).called("Angel, Demon, and/or Dragon card");
    library::look_at_top_select(g, item.controller, item.object, 6, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        look_at_six_for_angel_demon_and_dragon,
        "When Kaalia enters, look at the top six cards of your library. You may reveal an Angel card, a Demon card, and/or a Dragon card from among them and put them into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::KAALIA_ZENITH_SEEKER
};

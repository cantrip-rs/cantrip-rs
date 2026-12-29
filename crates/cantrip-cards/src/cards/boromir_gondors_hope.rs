use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "A Human or artifact card" (CR 205.3m, 301.1), Human read through the words of Boromir's text (CR 612.2).
fn human_or_artifact_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let human = q.words(choice.source).subtype(Subtype::Human);
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        chars.has_subtype(human) || chars.is(CardType::Artifact)
    })
}

/// "Look at the top six cards of your library. You may reveal a Human or artifact card from among them and put it into your
/// hand. Put the rest on the bottom of your library in a random order." (CR 401.4, 701.20a)
fn look_for_a_human_or_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::up_to(1)).with(select::part(&(human_or_artifact_card as SelectFn), 0, "")).called("Human or artifact");
    library::look_at_top_select(g, item.controller, item.object, 6, rule, true, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        look_for_a_human_or_artifact,
        "Whenever Boromir enters or attacks, look at the top six cards of your library. You may reveal a Human or artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::BOROMIR_GONDORS_HOPE
};

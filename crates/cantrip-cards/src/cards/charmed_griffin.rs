use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::{hand, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn artifact_or_enchantment(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Artifact) || q.chars(card).is(CardType::Enchantment))
}

/// "An artifact or enchantment card", up to one: "may put".
const ARTIFACT_OR_ENCHANTMENT_CARD: Selection =
    Selection::of(select::up_to(1), &[part(&(artifact_or_enchantment as SelectFn), 0, "")]).called("artifact or enchantment");

/// "Each other player may put an artifact or enchantment card onto the battlefield from their hand" (CR 101.4): every player but
/// this ability's controller, all the chosen cards entering at once.
fn each_other_player_may_put_an_artifact_or_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    hand::each_may_put_onto_battlefield(g, &others, item.object, ARTIFACT_OR_ENCHANTMENT_CARD)
}

/// Flying is a core keyword (CR 702.9).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        each_other_player_may_put_an_artifact_or_enchantment,
        "When this creature enters, each other player may put an artifact or enchantment card onto the battlefield from their hand.",
    )],
    ..oracle::CHARMED_GRIFFIN
};

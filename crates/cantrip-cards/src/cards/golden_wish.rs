use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{outside, select};
use cantrip_oracle as oracle;

/// "An artifact or enchantment card": a card that is an artifact or an enchantment (CR 205.2a), judged as it is outside the game.
fn artifact_or_enchantment(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Artifact) || q.chars(card).is(CardType::Enchantment))
}

const ARTIFACT_OR_ENCHANTMENT: select::Part = select::part(&(artifact_or_enchantment as SelectFn), 0, "");
const ARTIFACT_OR_ENCHANTMENT_CARD: select::Selection = select::Selection::of(select::up_to(1), &[ARTIFACT_OR_ENCHANTMENT]).called("artifact or enchantment");

fn reveal_an_artifact_or_enchantment_card_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    outside::may_reveal_card_into_hand_and_exile_this(g, item, ARTIFACT_OR_ENCHANTMENT_CARD)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_an_artifact_or_enchantment_card_and_exile_this),
    ..oracle::GOLDEN_WISH
};

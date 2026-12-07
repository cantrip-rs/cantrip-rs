use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{hand, mana, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "A nonartifact, nonland card" (CR 205.2a): a card that has neither of those card types.
fn nonartifact_nonland(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| {
        let chars = q.chars(card);
        !chars.is(CardType::Artifact) && !chars.is(CardType::Land)
    })
}

const NONARTIFACT_NONLAND: Part = part(&(nonartifact_nonland as SelectFn), 0, "");

/// "You may exile a card": up to one.
const EXILE_UP_TO_ONE: Selection = Selection::of(select::up_to(1), &[NONARTIFACT_NONLAND]).called("nonartifact, nonland");

/// Imprint (CR 607.2a): "you may exile a nonartifact, nonland card from your hand", exiled with this artifact.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, EXILE_UP_TO_ONE)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any of the exiled card's colors.")
            .colors_from(mana::colors_of_cards_exiled_with_this),
        triggered(THIS_ENTERS, imprint, "Imprint \u{2014} When this artifact enters, you may exile a nonartifact, nonland card from your hand."),
    ],
    ..oracle::CHROME_MOX
};

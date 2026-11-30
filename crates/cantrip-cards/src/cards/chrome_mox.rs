use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{choose, mana, triggers::THIS_ENTERS};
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

/// Imprint (CR 607.2a): "you may exile a nonartifact, nonland card from your hand", exiled with this artifact. The choice is
/// over the whole hand, asked whenever it holds a card, so being asked tells the other players nothing of what is in it
/// (CR 400.2); with no card that qualifies, nothing can be chosen and nothing is exiled. Their own hand is not revealed.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let cards = choose::select(g, item.controller, item.object, Purpose::Exile, hand, EXILE_UP_TO_ONE)?;
    g.exile_with(&cards, g.linked(item), false);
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

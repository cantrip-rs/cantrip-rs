use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::copy::copy_the_exiled_card;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::{hand, triggers::{EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "An instant card" (CR 205.2a): a card with the instant type as it is in the hand. Its mana value is no limit.
fn instant_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Instant))
}

const INSTANT: Part = part(&(instant_card as SelectFn), 0, "");

/// "You may exile an instant card": up to one.
const EXILE_UP_TO_ONE: Selection = Selection::of(select::up_to(1), &[INSTANT]).called("instant card");

/// Imprint (CR 607.2a): "you may exile an instant card from your hand", exiled with this Equipment. Only the enters trigger
/// imprints; attaching it to a creature does not (the rulings).
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, EXILE_UP_TO_ONE)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, imprint, "Imprint \u{2014} When this Equipment enters, you may exile an instant card from your hand."),
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            copy_the_exiled_card,
            "Whenever equipped creature deals combat damage to a player, you may copy the exiled card. If you do, you may cast the copy without paying its mana cost.",
        ),
        equip(mana("{4}"), "Equip {4}"),
    ],
    ..oracle::SPELLBINDER
};

use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::select::{up_to, Part, Selection};
use cantrip_mechanics::{hand, targets, tokens};
use cantrip_oracle as oracle;

/// "A creature or battle card" (CR 205.2a): a card whose types, as it is in the hand, include creature or battle.
fn creature_or_battle(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) || q.chars(card).is(CardType::Battle))
}

const CREATURE_OR_BATTLE: Part = part(&(creature_or_battle as SelectFn), 0, "");
const CREATURE_OR_BATTLE_CARD: Selection = Selection::of(up_to(1), &[CREATURE_OR_BATTLE]).called("creature or battle");

/// "Target opponent reveals their hand. You may choose a creature or battle card from it. If you do, that player discards that
/// card. If you don't, incubate 3" (CR 701.53a): no card chosen, whether or not there was one to choose, is an Incubator for you.
fn reveal_then_discard_or_incubate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    if hand::reveal_and_may_choose_discard(g, item, opponent, CREATURE_OR_BATTLE_CARD)? {
        return Ok(());
    }
    tokens::incubate_n::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], reveal_then_discard_or_incubate),
    ..oracle::TRAUMATIC_REVELATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];

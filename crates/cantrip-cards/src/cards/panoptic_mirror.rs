use cantrip_api::*;
use cantrip_mechanics::copy::may_cast_a_copy_without_paying;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{choose, effects, hand, triggers};
use cantrip_oracle as oracle;

const COPY_A_CARD: Question = Question::new(
    "Copy",
    "copy a card exiled with this artifact?",
    "If you do, you may then cast the copy without paying its mana cost",
    "Copy one",
    "Don't copy",
);

/// "Imprint \u{2014} {X}, {T}: You may exile an instant or sorcery card with mana value X from your hand" (CR 607.2a, 602.2, 107.3):
/// up to one card, exiled with this artifact. X may be 0 (CR 107.3b), so a card of mana value 0 is a legal choice.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::new(select::up_to(1))
        .with(select::INSTANT_OR_SORCERY)
        .with(select::mana_value_exactly(item.x))
        .called("instant or sorcery card");
    hand::exile_from_your_hand_with(g, item, rule)?;
    Ok(())
}

/// "At the beginning of your upkeep, you may copy a card exiled with this artifact. If you do, you may cast the copy without
/// paying its mana cost" (CR 707.12, 608.2g): with no card exiled nothing is asked (the rulings). When several are exiled, the
/// controller chooses one of them (CR 608.2d); one "you may" decides whether to copy it, then the copy may be cast free.
fn copy_one_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = g.exiled_with(g.linked(item));
    if exiled.is_empty() || !effects::ask_may(g, you, item.object, Purpose::Ask(&COPY_A_CARD))? {
        return Ok(());
    }
    let chosen = choose::select(
        g,
        you,
        item.object,
        Purpose::Choose,
        exiled,
        Selection::of(select::exactly(1), &[]).called("card exiled with this artifact"),
    )?;
    for card in chosen {
        may_cast_a_copy_without_paying(g, you, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{X}").and(TAP), imprint,
            "Imprint \u{2014} {X}, {T}: You may exile an instant or sorcery card with mana value X from your hand."),
        triggered(triggers::YOUR_UPKEEP, copy_one_exiled,
            "At the beginning of your upkeep, you may copy a card exiled with this artifact. If you do, you may cast the copy without paying its mana cost."),
    ],
    ..oracle::PANOPTIC_MIRROR
};

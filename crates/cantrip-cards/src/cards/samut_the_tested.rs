use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{damage_divided, effects, library, targets};
use cantrip_oracle as oracle;

fn creature_or_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) || q.chars(card).is(CardType::Planeswalker))
}

/// "Up to two creature and/or planeswalker cards": two of one kind, or one of each.
const UP_TO_TWO: Selection =
    Selection::of(select::up_to(2), &[select::part(&(creature_or_planeswalker as SelectFn), 0, "")]).called("creature and/or planeswalker");

/// "Samut deals 2 damage divided as you choose among one or two targets." (CR 601.2d): the division was made as it was activated.
fn divided(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

/// "Search your library for up to two creature and/or planeswalker cards, put them onto the battlefield, then shuffle." (CR 701.23)
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, UP_TO_TWO, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_gains_double_strike, "+1: Up to one target creature gains double strike until end of turn.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(-2), divided, "\u{2212}2: Samut deals 2 damage divided as you choose among one or two targets.")
            .targets(&[targets::ANY.between(1, 2)])
            .divide(Divide { total: 2, reads: None }),
        ability(
            loyalty(-7),
            search,
            "\u{2212}7: Search your library for up to two creature and/or planeswalker cards, put them onto the battlefield, then shuffle.",
        ),
    ],
    ..oracle::SAMUT_THE_TESTED
};

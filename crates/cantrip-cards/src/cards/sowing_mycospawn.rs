use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::library::{Find, search_to_battlefield};
use cantrip_oracle as oracle;

/// Search your library for a land card, put it onto the battlefield, then shuffle (CR 701.23b: it may find nothing).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_to_battlefield(g, item.controller, item.object, Find::ONE, false, |q, c| q.chars(c).is(CardType::Land))?;
    Ok(())
}

/// Kicker {1}{C} (CR 702.33, 107.4c).
const KICKER_COST: ManaCost = ManaCost { generic: 1, symbols: [0, 0, 0, 0, 0, 1], ..ManaCost::ZERO };

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    kicker: kicker(KICKER_COST),
    abilities: &[
        triggered(cantrip_mechanics::triggers::CAST_THIS_SPELL, search, "When you cast this spell, search your library for a land card, put it onto the battlefield, then shuffle."),
        triggered(cantrip_mechanics::triggers::CAST_THIS_SPELL, effects::exile_first_target, "When you cast this spell, if it was kicked, exile target land.")
            .condition(was_kicked)
            .targets(&[targets::LAND]),
    ],
    ..oracle::SOWING_MYCOSPAWN
};

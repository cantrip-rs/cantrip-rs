use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice another permanent" (CR 701.21a, 608.2d): no "may" - as the ability resolves, Korvold's controller chooses one of
/// the other permanents they control, of any type, a land or a token as well, and sacrifices it; with none to sacrifice nothing
/// happens (the rulings). Korvold itself is never one.
fn sacrifice_another_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice(g, item.controller, item.object, select::another_permanents(select::as_many_as_can(1)))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            sacrifice_another_permanent,
            "Whenever Korvold enters or attacks, sacrifice another permanent.",
        ),
        // "Whenever you sacrifice a permanent" (CR 701.21a, 603.2c, 603.10a): each permanent of yours sacrificed, as a cost or by
        // an effect, yours or an opponent's, Korvold itself included - then only the card is drawn (the rulings).
        triggered(
            triggers::YOU_SACRIFICE_A_PERMANENT,
            effects::plus_one_counter_on_this_and_draw_a_card,
            "Whenever you sacrifice a permanent, put a +1/+1 counter on Korvold and draw a card.",
        ),
    ],
    ..oracle::KORVOLD_FAE_CURSED_KING
};

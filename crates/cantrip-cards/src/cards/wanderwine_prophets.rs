use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{champion, effects, triggers};
use cantrip_oracle as oracle;

/// "A Merfolk" (CR 205.3m, 612.2): any permanent with that type, this creature among them.
const A_MERFOLK: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Merfolk)]).called("Merfolk");

/// "You may sacrifice a Merfolk. If you do, take an extra turn after this one." (CR 608.2c, 500.7).
fn may_sacrifice_a_merfolk_for_an_extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, A_MERFOLK)?.is_empty() {
        g.add_extra_turns(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        champion::A_MERFOLK,
        champion::WHEN_THIS_LEAVES,
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_sacrifice_a_merfolk_for_an_extra_turn,
            "Whenever this creature deals combat damage to a player, you may sacrifice a Merfolk. If you do, take an extra turn after this one.",
        ),
    ],
    ..oracle::WANDERWINE_PROPHETS
};

use cantrip_api::*;
use cantrip_mechanics::{regenerate, triggers};
use cantrip_oracle as oracle;

/// "That creature's controller loses that much life" (CR 119.3, 603.2): the player who controls the creature dealt the damage as
/// this resolves, or controlled it last if it has gone (CR 608.2h), loses the damage the trigger's event dealt.
fn that_creatures_controller_loses_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        g.lose_life(g.controller(creature), item.matched_damage_amount() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            that_creatures_controller_loses_that_much_life,
            "Whenever this creature deals combat damage to a creature, that creature's controller loses that much life.",
        )
        .damage_amount(),
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
    ],
    ..oracle::FLAYED_NIM
};

use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// Whether you control no creature other than `asker.source` (the intervening "if" of the trigger).
fn you_control_no_other_creature(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && q.chars(id).is(CardType::Creature))
}

/// "...look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your
/// library in any order." (CR 401.4).
fn look_at_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, 4, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        look_at_top_four,
        "Whenever this creature deals combat damage to a player, if you control no other creatures, look at the top four cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.",
    )
    .condition(you_control_no_other_creature)],
    ..oracle::LONE_REVENANT
};

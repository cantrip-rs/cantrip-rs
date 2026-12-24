use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control a blue or red permanent" (CR 603.4): asked as the trigger is put on the stack and again as it resolves. Blue and
/// red are words of this object's rules text, read through its words (CR 612).
fn you_control_a_blue_or_red_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let blue = q.words(asker.source).color(Color::Blue);
    let red = q.words(asker.source).color(Color::Red);
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).colors.has(blue) || q.chars(id).colors.has(red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "Whenever this creature deals combat damage to a player, if you control a blue or red permanent, you may discard a card. If you do, draw a card.",
    )
    .condition(you_control_a_blue_or_red_permanent)],
    ..oracle::WANDERING_CHAMPION
};

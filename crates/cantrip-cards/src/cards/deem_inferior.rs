use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each card you've drawn this turn." (CR 601.2f, 118.7a, 121.1): generic mana only.
fn cheaper(q: &dyn Query, _: ObjectId, you: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(history::drawn_this_turn(q, you) as u32)
}

/// "The owner of target nonland permanent puts it into their library second from the top or on the bottom." (CR 401.4).
fn put_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    effects::owner_puts_into_library_second_from_top_or_on_the_bottom(g, item, permanent)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cheaper],
    spell: spell(&[targets::NONLAND_PERMANENT], put_into_library),
    labels: &["Second from the top", "On the bottom"],
    ..oracle::DEEM_INFERIOR
};

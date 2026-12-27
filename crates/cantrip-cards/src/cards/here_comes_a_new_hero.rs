use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with mana value X or less" (CR 107.3a, 202.3): judged against the X already announced as the
/// targets are chosen, and again as the spell resolves.
fn creature_with_mana_value_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::mana_value_is_x_or_less(q, id))
}

/// "Target player draws X cards. Create a token that's a copy of up to one target creature with mana value X or less." (CR 608.2b): each
/// half does what it can when the other's target is illegal or not chosen.
fn draw_then_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, u32::from(item.x));
    let Some(creature) = targets::object(g, item, 1) else { return Ok(()) };
    g.create_token_copies_of(g.copiable_values(creature), item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER, target(creature_with_mana_value_x_or_less).optional()], draw_then_copy),
    ..oracle::HERE_COMES_A_NEW_HERO
};

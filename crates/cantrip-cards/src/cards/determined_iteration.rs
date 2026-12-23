use cantrip_api::*;
use cantrip_mechanics::{copy, populate, triggers};
use cantrip_oracle as oracle;

/// "Populate. The token created this way gains haste. Sacrifice it at the beginning of the next end step." (CR 701.36a, 611.2a, 603.7c):
/// haste is given to the token and is no part of what a copy of it copies, and the sacrifice is of that token alone, by the card's
/// first delayed ability.
fn populate_hasty_and_sacrifice_it_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(token) = populate::choose_creature_token(g, item)? else { return Ok(()) };
    let values = g.copiable_values(token);
    copy::create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::Indefinite, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        populate_hasty_and_sacrifice_it_at_end_step,
        "At the beginning of combat on your turn, populate. The token created this way gains haste. Sacrifice it at the beginning of the next end step.",
    )],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::DETERMINED_ITERATION
};

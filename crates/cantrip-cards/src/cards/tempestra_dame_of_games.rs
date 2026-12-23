use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of another target creature you control, except it isn't legendary. It gains haste. Sacrifice it at the
/// beginning of the next end step" (CR 707.2, 707.9b, 613.1f, 603.7): the copy has the target's copiable values without the legendary
/// supertype, and haste is an effect on the token, not a copiable value. Nothing happens if the target is no longer legal (CR 608.2b).
fn copy_nonlegendary_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target).nonlegendary();
    copy::create_token_copy_with_haste_sacrificed_at_end_step(g, item, values, Duration::Indefinite, 0)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(TAP).and(sacrifice(1, targets::filters::artifact)),
        copy_nonlegendary_with_haste,
        "{2}{R}, {T}, Sacrifice an artifact: Create a token that's a copy of another target creature you control, except it isn't legendary. It gains haste. Sacrifice it at the beginning of the next end step.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::TEMPESTRA_DAME_OF_GAMES
};

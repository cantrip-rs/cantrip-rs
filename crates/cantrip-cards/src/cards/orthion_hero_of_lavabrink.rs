use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, targets};
use cantrip_oracle as oracle;

/// "Create five tokens that are copies of another target creature you control. They gain haste. Sacrifice them at the beginning of the
/// next end step." (CR 707.2, 613.1f, 603.7c): the target's copiable values as the ability resolves; the tokens enter together, and one
/// delayed ability sacrifices every one of them.
fn copy_five_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(target);
    let tokens = copy::create_token_copies_with_haste(g, item, values, Duration::Indefinite, 5)?;
    delayed::at_next_end_step_about(g, item, 0, &tokens);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}").and(TAP),
            copy::create_copy_of_target_with_haste_sacrificed_at_end_step,
            "{1}{R}, {T}: Create a token that's a copy of another target creature you control. It gains haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])
        .sorcery_speed(),
        ability(
            cost("{6}{R}{R}{R}").and(TAP),
            copy_five_with_haste,
            "{6}{R}{R}{R}, {T}: Create five tokens that are copies of another target creature you control. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    delayed: &[copy::SACRIFICE_IT_AT_END_STEP],
    ..oracle::ORTHION_HERO_OF_LAVABRINK
};

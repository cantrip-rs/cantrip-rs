use cantrip_api::*;
use cantrip_mechanics::{hand, targets};
use cantrip_oracle as oracle;

/// "Target player reveals X cards from their hand and you choose one of them. That player discards that card." (CR 107.3a, 608.2d,
/// 701.9a): X is the number announced; the target player chooses which cards to reveal, and the Interrogator's controller which of
/// those is discarded.
fn reveal_x_you_choose_one_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::reveals_some_you_choose_one_to_discard(g, item, player, u32::from(item.x))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{B}").and(TAP),
        reveal_x_you_choose_one_discards,
        "{X}{B}, {T}: Target player reveals X cards from their hand and you choose one of them. That player discards that card. Activate only as a sorcery.",
    )
    .targets(&[targets::PLAYER])
    .sorcery_speed()],
    ..oracle::CABAL_INTERROGATOR
};

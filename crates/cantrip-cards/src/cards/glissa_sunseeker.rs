use cantrip_api::*;
use cantrip_mechanics::{destroy_target, mana, targets};
use cantrip_oracle as oracle;

/// "{T}: Destroy target artifact if its mana value is equal to the amount of unspent mana you have." (CR 608.2h, 106.4): both numbers
/// are read as the ability resolves; the unspent mana is what is in your mana pool then.
fn destroy_if_mana_value_matches_unspent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    if g.mana_value(artifact) == mana::unspent(g.state(), item.controller) {
        destroy_target(g, item, 0);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, destroy_if_mana_value_matches_unspent, "{T}: Destroy target artifact if its mana value is equal to the amount of unspent mana you have.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::GLISSA_SUNSEEKER
};

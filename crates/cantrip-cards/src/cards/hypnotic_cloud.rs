use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card. If this spell was kicked, that player discards three cards instead." (CR 701.9a, 702.33): the
/// player discards the number chosen as the spell resolves, from whether its kicker was paid (CR 608.2c).
fn hypnotic_cloud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::target_player_discards::<3>(g, item)
    } else {
        effects::target_player_discards::<1>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{4}")),
    spell: spell(&[targets::PLAYER], hypnotic_cloud),
    ..oracle::HYPNOTIC_CLOUD
};

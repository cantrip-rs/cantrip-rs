use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Hurloon Battle Hymn deals 4 damage to target creature or planeswalker. If this spell was kicked, you gain 4 life." The damage
/// is dealt to the first target (CR 120.3, 608.2b); the life is gained only if the kicker was paid (CR 119.1, 608.2c, 702.33a).
fn hurloon_battle_hymn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<4>(g, item)?;
    if item.kicked > 0 {
        effects::gain_life(g, item, 4)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}")),
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], hurloon_battle_hymn),
    ..oracle::HURLOON_BATTLE_HYMN
};

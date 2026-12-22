use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this enchantment leaves the battlefield, you lose 10 life." (CR 608.2, 119.3).
fn lose_10_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 10);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::gain_life(g, item, 10),
            "When this enchantment enters, you gain 10 life.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            lose_10_life,
            "When this enchantment leaves the battlefield, you lose 10 life.",
        ),
    ],
    ..oracle::DELUSIONS_OF_MEDIOCRITY
};

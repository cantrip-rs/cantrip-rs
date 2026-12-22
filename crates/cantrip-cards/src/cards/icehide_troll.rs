use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature gets +2/+0 and gains indestructible until end of turn. Tap it." (CR 608.2c): the tap is the second sentence of
/// the effect, not a cost, and is done if this creature is still on the battlefield.
fn gets_plus_two_indestructible_then_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains_indestructible::<2, 0>(g, item)?;
    if targets::permanent(g, item.object) {
        g.tap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{S}{S}"),
        gets_plus_two_indestructible_then_tap,
        "{S}{S}: This creature gets +2/+0 and gains indestructible until end of turn. Tap it.",
    )],
    ..oracle::ICEHIDE_TROLL
};

use cantrip_api::*;
use cantrip_mechanics::{effects, metalcraft, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This creature gets +3/+3 and gains haste until end of turn" (CR 611.2a).
fn berserk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 3, 3, Keyword::Haste)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        berserk,
        "Metalcraft — When this creature enters, if you control three or more artifacts, this creature gets +3/+3 and gains haste until end of turn.",
    )
    .condition(metalcraft)],
    ..oracle::BLADE_TRIBE_BERSERKERS
};

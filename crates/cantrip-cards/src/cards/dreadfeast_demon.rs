use cantrip_api::*;
use cantrip_mechanics::{copy, lands, sacrifice_a_creature_not_of_subtype, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a non-Demon creature. If you do, create a token that's a copy of this creature" (CR 701.21a, 608.2c, 608.2h).
fn feast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !sacrifice_a_creature_not_of_subtype::<{ lands::sub(Subtype::Demon) }>(g, item)?.is_empty() {
        copy::create_token_copy_of_it(g, item, |_, values| values)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        feast,
        "At the beginning of your end step, sacrifice a non-Demon creature. If you do, create a token that's a copy of this creature.",
    )],
    ..oracle::DREADFEAST_DEMON
};

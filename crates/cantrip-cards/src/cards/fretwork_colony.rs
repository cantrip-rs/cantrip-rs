use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put a +1/+1 counter on this creature and you lose 1 life." Both happen in one resolution.
fn counter_and_lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    effects::you_lose_life::<1>(g, item)
}

/// "This creature can't block." (CR 604.1) is the CantBlock keyword, as on Aesthir Glider.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[triggered(
        YOUR_UPKEEP,
        counter_and_lose_1_life,
        "At the beginning of your upkeep, put a +1/+1 counter on this creature and you lose 1 life.",
    )],
    ..oracle::FRETWORK_COLONY
};

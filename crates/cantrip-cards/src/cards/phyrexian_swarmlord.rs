use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, create a 1/1 green Phyrexian Insect creature token with infect for each poison counter your
/// opponents have" (CR 111.1): the poison counters of all opponents together, counted as the ability resolves (CR 608.2h).
fn create_an_infect_insect_for_each_poison_your_opponents_have(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count: u32 = g.state().opponents(item.controller).map(|p| g.state().player(p).poison()).sum();
    tokens::create(g, item.controller, &tokens::PHYREXIAN_INSECT, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        create_an_infect_insect_for_each_poison_your_opponents_have,
        "At the beginning of your upkeep, create a 1/1 green Phyrexian Insect creature token with infect for each poison counter your opponents have.",
    )],
    ..oracle::PHYREXIAN_SWARMLORD
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_INSECT];

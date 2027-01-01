use cantrip_api::*;
use cantrip_mechanics::{effects, spore, tokens, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Put a spore counter on each Fungus you control." (CR 122.1, 205.3m, 608.2): every permanent with the creature type, this
/// one among them and one that makes no use of the counters too (the ruling, 2006-09-25).
fn spore_on_each_fungus(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_each_of_subtype_you_control(g, item, Subtype::Fungus, CounterKind::Spore, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, spore_on_each_fungus, "At the beginning of your upkeep, put a spore counter on each Fungus you control."),
        spore::SAPROLING,
    ],
    ..oracle::SPORESOWER_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

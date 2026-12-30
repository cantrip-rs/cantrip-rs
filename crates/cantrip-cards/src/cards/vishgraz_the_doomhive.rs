use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn create_three_mites(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_MITE, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_three_mites,
        "When Vishgraz enters, create three 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\"",
    )],
    statics: &[static_ability(Layer::PtModify, statics::itself, statics::plus_one_per_opposing_poison, "Vishgraz gets +1/+1 for each poison counter your opponents have.")],
    ..oracle::VISHGRAZ_THE_DOOMHIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];

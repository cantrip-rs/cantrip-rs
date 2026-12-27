use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

fn create_three_mites(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_MITE, 3)?;
    Ok(())
}

/// "Vishgraz gets +1/+1 for each poison counter your opponents have." (CR 613.4c): all opponents' counters together, read whenever
/// characteristics are computed, so counters given by combat damage count at once.
fn plus_one_per_opposing_poison(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let you = state.obj(source).controller;
    let poison: i32 = state.opponents(you).map(|opponent| state.player(opponent).poison() as i32).sum();
    chars.power = chars.power.map(|v| v + poison);
    chars.toughness = chars.toughness.map(|v| v + poison);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        create_three_mites,
        "When Vishgraz enters, create three 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\"",
    )],
    statics: &[static_ability(Layer::PtModify, statics::itself, plus_one_per_opposing_poison, "Vishgraz gets +1/+1 for each poison counter your opponents have.")],
    ..oracle::VISHGRAZ_THE_DOOMHIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];

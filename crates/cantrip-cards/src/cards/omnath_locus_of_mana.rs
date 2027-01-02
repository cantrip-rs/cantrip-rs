use cantrip_api::*;
use cantrip_mechanics::{mana::your_unspent_mana_of, statics};
use cantrip_oracle as oracle;

/// "Omnath gets +1/+1 for each unspent green mana you have" (CR 106.4, 613.4c, 612.2): counted each time the layers are,
/// restricted green mana included; "green" read through the words of Omnath's text.
fn one_one_per_unspent_green_mana(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let green = q.words(source).color(Color::Green).mana();
    let state = q.state();
    let you = state.obj(source).controller;
    let n = (state.player(you).pool.get(green) + state.restricted_of(you).map(|(_, pool)| pool.get(green)).sum::<u32>()) as i32;
    chars.power = chars.power.map(|power| power + n);
    chars.toughness = chars.toughness.map(|toughness| toughness + n);
}

pub static CARD: CardDef = CardDef {
    // "You don't lose unspent green mana as steps and phases end."
    mana_kept: &[your_unspent_mana_of::<{ Color::Green as usize }>],
    statics: &[static_ability(Layer::PtModify, statics::itself, one_one_per_unspent_green_mana, "Omnath gets +1/+1 for each unspent green mana you have.")],
    ..oracle::OMNATH_LOCUS_OF_MANA
};

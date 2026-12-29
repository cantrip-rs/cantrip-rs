use cantrip_api::*;
use cantrip_mechanics::{mana, statics, triggers};
use cantrip_oracle as oracle;

/// "Omnath gets +1/+1 for each unspent mana you have" (CR 106.4, 613.4c): counted each time the layers are, so it follows the
/// pool at once.
fn one_one_per_unspent_mana(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = q.state();
    let n = mana::unspent(state, state.obj(source).controller) as i32;
    chars.power = chars.power.map(|power| power + n);
    chars.toughness = chars.toughness.map(|toughness| toughness + n);
}

/// "If you would lose unspent mana, that mana becomes colorless instead" (CR 106.4, 614.1a): the controller's mana only; what
/// restricts it stays on it (ruling).
fn your_unspent_mana_becomes_colorless(_: &dyn Query, asker: &Asker, player: PlayerId) -> Option<Mana> {
    (player == asker.controller).then_some(Mana::C)
}

fn add_two_colorless(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::C, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::LANDFALL, add_two_colorless, "Landfall \u{2014} Whenever a land you control enters, add {C}{C}.").produces_mana()],
    statics: &[static_ability(Layer::PtModify, statics::itself, one_one_per_unspent_mana, "Omnath gets +1/+1 for each unspent mana you have.")],
    mana_lost_becomes: &[your_unspent_mana_becomes_colorless],
    ..oracle::OMNATH_LOCUS_OF_THE_VOID
};

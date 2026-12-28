use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}. You gain 1 life." A mana ability (CR 605.1a; its ruling: it can't be responded to): the life is gained as
/// it resolves.
fn add_c_and_gain(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::C, 1);
    g.gain_life(asker.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C).by(add_c_and_gain), "{T}: Add {C}. You gain 1 life.")],
    ..oracle::PRISTINE_TALISMAN
};

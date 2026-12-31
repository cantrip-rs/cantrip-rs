use cantrip_api::*;
use cantrip_mechanics::permanents_with_subtype_you_control;
use cantrip_oracle as oracle;

/// "You gain X life and each opponent loses X life, where X is the number of Knights you control." (CR 119.3, 608.2h): X is counted
/// as the spell resolves, so the Swordmaster, still on the stack as Curry Favor, is not counted.
fn curry_favor(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let knight = g.words(item.object).subtype(Subtype::Knight);
    let x = permanents_with_subtype_you_control(&*g, item.controller, knight) as i32;
    g.gain_life(item.controller, x);
    g.each_opponent_loses_life(item.controller, x);
    Ok(())
}

/// The adventure face: Curry Favor is a sorcery on the adventure side, and the card goes to exile as it resolves (CR 716.3d).
pub static CURRY_FAVOR: CardDef = CardDef {
    spell: spell(&[], curry_favor),
    ..oracle::CURRY_FAVOR
};

/// Lifelink is the printed keyword. The creature face is cast from hand or, after its adventure, from exile.
pub static CARD: CardDef = CardDef {
    adventure: Some(&CURRY_FAVOR),
    ..oracle::SMITTEN_SWORDMASTER
};

pub static EXTRA: &[&CardDef] = &[&CURRY_FAVOR];
